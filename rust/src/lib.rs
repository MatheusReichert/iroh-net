
use std::sync::Arc;
use iroh::{
    Endpoint, EndpointAddr,
    endpoint::Connection,
    protocol::{AcceptError, ProtocolHandler, Router},
};
use tokio::runtime::Runtime;

uniffi::setup_scaffolding!();

const ALPN: &[u8] = b"iroh/ping/0";

// ─── IrohNode ──────────────────────────────────────────────────────────────

/// A running Iroh endpoint.
#[derive(uniffi::Object)]
pub struct IrohNode {
    endpoint: Endpoint,
    _runtime: Arc<Runtime>,
}

#[uniffi::export]
impl IrohNode {
    /// Returns the node's public key (node id) as a hex string.
    pub fn node_id(&self) -> String {
        self.endpoint.secret_key().public().to_string()
    }

    /// Returns the node address as a JSON string (node-id + addrs).
    pub fn addr(&self) -> Result<String, BindingError> {
        let addr = self.endpoint.addr();
        serde_json::to_string(&addr).map_err(|_| BindingError::Generic)
    }
}

/// Spawn a new in-memory Iroh endpoint.
#[uniffi::export]
pub fn create_node() -> Result<Arc<IrohNode>, BindingError> {
    let runtime = Arc::new(Runtime::new().map_err(|_| BindingError::Generic)?);
    let endpoint = runtime.block_on(async {
        Endpoint::bind().await.map_err(|_| BindingError::Generic)
    })?;
    Ok(Arc::new(IrohNode { endpoint, _runtime: runtime }))
}

// ─── PingServer ─────────────────────────────────────────────────────────────

/// A Iroh Ping server that accepts incoming ping connections.
#[derive(Debug, Clone)]
struct PingHandler {
    pings_recv: Arc<std::sync::atomic::AtomicU64>,
}

impl ProtocolHandler for PingHandler {
    async fn accept(&self, connection: Connection) -> n0_error::Result<(), AcceptError> {
        let node_id = connection.remote_id();
        println!("[server] accepted connection from {node_id}");

        let (mut send, mut recv) = connection.accept_bi().await?;
        let req = recv.read_to_end(4).await.map_err(AcceptError::from_err)?;
        assert_eq!(&req, b"PING");

        self.pings_recv.fetch_add(1, std::sync::atomic::Ordering::Relaxed);

        send.write_all(b"PONG").await.map_err(AcceptError::from_err)?;
        send.finish()?;
        connection.closed().await;
        Ok(())
    }
}

#[derive(uniffi::Object)]
pub struct PingServer {
    router: Router,
    pings_recv: Arc<std::sync::atomic::AtomicU64>,
    runtime: Arc<Runtime>,
}

#[uniffi::export]
impl PingServer {
    /// The number of pings received so far.
    pub fn pings_received(&self) -> u64 {
        self.pings_recv.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Returns the server's node address as a JSON string.
    pub fn addr(&self) -> Result<String, BindingError> {
        let addr = self.router.endpoint().addr();
        serde_json::to_string(&addr).map_err(|_| BindingError::Generic)
    }

    /// Returns just the node ID (public key) as a hex string.
    /// Clients can use this alone to connect via the relay network.
    pub fn node_id(&self) -> String {
        self.router.endpoint().secret_key().public().to_string()
    }

    /// Shuts down the server.
    pub fn shutdown(&self) -> Result<(), BindingError> {
        self.runtime.block_on(async {
            self.router.shutdown().await.map_err(|_| BindingError::Generic)
        })
    }
}

/// Start a Ping server on a new endpoint. Returns immediately; accepts in background.
#[uniffi::export]
pub fn start_ping_server() -> Result<Arc<PingServer>, BindingError> {
    let runtime = Arc::new(Runtime::new().map_err(|_| BindingError::Generic)?);
    let pings_recv = Arc::new(std::sync::atomic::AtomicU64::new(0));
    let handler = PingHandler { pings_recv: pings_recv.clone() };

    let router = runtime.block_on(async {
        let endpoint = Endpoint::bind().await.map_err(|_| BindingError::Generic)?;
        let router = Router::builder(endpoint)
            .accept(ALPN, handler)
            .spawn();
        Ok::<Router, BindingError>(router)
    })?;

    Ok(Arc::new(PingServer {
        router,
        pings_recv,
        runtime,
    }))
}

// ─── PingClient ─────────────────────────────────────────────────────────────

#[derive(uniffi::Object)]
pub struct PingClient {
    endpoint: Endpoint,
    pings_sent: Arc<std::sync::atomic::AtomicU64>,
    runtime: Arc<Runtime>,
}

#[uniffi::export]
impl PingClient {
    /// Returns the number of successful pings sent.
    pub fn pings_sent(&self) -> u64 {
        self.pings_sent.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Sends a PING to the provided address and returns the round-trip time in milliseconds.
    ///
    /// Accepts either:
    /// - A full JSON `EndpointAddr` as returned by `addr()` (e.g. `{"id":"...","addrs":[...]}`)
    /// - A bare hex node ID string (e.g. `"2704d647..."`) — iroh will route via relay
    pub fn ping(&self, addr_json: String) -> Result<u64, BindingError> {
        let addr: EndpointAddr = {
            let trimmed = addr_json.trim();
            if trimmed.starts_with('{') {
                // Full JSON NodeAddr
                serde_json::from_str(trimmed)
                    .map_err(|e| { eprintln!("[iroh-binding] addr parse error: {e}\nraw: {addr_json}"); BindingError::InvalidAddress })?
            } else {
                // Bare hex node ID → convert via relay
                let key: iroh::PublicKey = trimmed.parse()
                    .map_err(|e| { eprintln!("[iroh-binding] node ID parse error: {e}\nraw: {addr_json}"); BindingError::InvalidAddress })?;
                EndpointAddr::from(key)
            }
        };

        let sent = self.pings_sent.clone();
        self.runtime.block_on(async {
            let conn = self.endpoint.connect(addr, ALPN).await
                .map_err(|_| BindingError::ConnectionFailed)?;

            let (mut send, mut recv) = conn.open_bi().await
                .map_err(|_| BindingError::ConnectionFailed)?;

            let start = std::time::Instant::now();
            send.write_all(b"PING").await.map_err(|_| BindingError::ConnectionFailed)?;
            send.finish().map_err(|_| BindingError::ConnectionFailed)?;

            let response = recv.read_to_end(4).await
                .map_err(|_| BindingError::ConnectionFailed)?;

            if response != b"PONG" {
                return Err(BindingError::UnexpectedResponse);
            }
            let rtt_ms = start.elapsed().as_millis() as u64;
            sent.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            conn.close(0u32.into(), b"bye!");
            Ok(rtt_ms)
        })
    }
}

/// Create a new Ping client endpoint.
#[uniffi::export]
pub fn create_ping_client() -> Result<Arc<PingClient>, BindingError> {
    let runtime = Arc::new(Runtime::new().map_err(|_| BindingError::Generic)?);
    let endpoint = runtime.block_on(async {
        Endpoint::bind().await.map_err(|_| BindingError::Generic)
    })?;
    Ok(Arc::new(PingClient {
        endpoint,
        pings_sent: Arc::new(std::sync::atomic::AtomicU64::new(0)),
        runtime,
    }))
}

// ─── Error ──────────────────────────────────────────────────────────────────

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum BindingError {
    #[error("Generic error")]
    Generic,
    #[error("Invalid node address")]
    InvalidAddress,
    #[error("Connection failed")]
    ConnectionFailed,
    #[error("Unexpected protocol response")]
    UnexpectedResponse,
}

using uniffi.iroh_dotnet_bindings;

namespace Iroh.Net.Ping;

/// <summary>
/// Application-level protocol name for Iroh Ping (equivalent to iroh-ping's ALPN constant).
/// </summary>
public static class PingProtocol
{
    public const string ALPN = "iroh/ping/0";
}

/// <summary>
/// Wraps a running Iroh Ping server (receives PING, responds with PONG).
/// Mirrors the Ping struct from the original iroh-ping Rust library.
/// </summary>
public sealed class PingServer : IDisposable
{
    private readonly global::uniffi.iroh_dotnet_bindings.PingServer _inner;

    internal PingServer(global::uniffi.iroh_dotnet_bindings.PingServer inner)
    {
        _inner = inner;
    }

    /// <summary>Number of PING messages received and responded to.</summary>
    public ulong PingsReceived => _inner.PingsReceived();

    /// <summary>
    /// The node address of this server as a JSON string.
    /// Share this with clients so they can connect.
    /// </summary>
    public string GetAddr() => _inner.Addr();

    /// <summary>
    /// The node ID (public key hex) of this server.
    /// Clients can use this alone to connect via the relay network.
    /// </summary>
    public string GetNodeId() => _inner.NodeId();

    /// <summary>Gracefully stops the server.</summary>
    public void Shutdown() => _inner.Shutdown();

    public void Dispose() => Shutdown();
}

/// <summary>
/// Wraps an Iroh Ping client endpoint (sends PING, receives PONG).
/// </summary>
public sealed class PingClient : IDisposable
{
    private readonly global::uniffi.iroh_dotnet_bindings.PingClient _inner;

    internal PingClient(global::uniffi.iroh_dotnet_bindings.PingClient inner)
    {
        _inner = inner;
    }

    /// <summary>Number of successful PING round-trips sent.</summary>
    public ulong PingsSent => _inner.PingsSent();

    /// <summary>
    /// Sends a PING to the peer at <paramref name="addrJson"/> and returns
    /// the round-trip time in milliseconds.
    /// </summary>
    /// <param name="addrJson">
    ///   JSON-serialized EndpointAddr as returned by <see cref="PingServer.GetAddr"/>.
    /// </param>
    public ulong Ping(string addrJson) => _inner.Ping(addrJson);

    public void Dispose() { /* endpoint cleans up on drop */ }
}

/// <summary>
/// Factory methods — mirrors the static API of iroh-ping.
/// </summary>
public static class IrohPing
{
    /// <summary>
    /// Start a new Ping server that listens for incoming pings.
    /// </summary>
    public static PingServer StartServer()
    {
        var inner = IrohDotnetBindingsMethods.StartPingServer();
        return new PingServer(inner);
    }

    /// <summary>
    /// Create a Ping client endpoint ready to send pings.
    /// </summary>
    public static PingClient CreateClient()
    {
        var inner = IrohDotnetBindingsMethods.CreatePingClient();
        return new PingClient(inner);
    }
}

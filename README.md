# ⚡ Iroh.Net

> [!IMPORTANT]
> This project is for **educational study purposes only**. It serves as an exploration of Rust-to-.NET FFI bindings using the Iroh networking stack and should not be used in production environments in its current state.

![Iroh.Net Banner](banner.png)

**Iroh.Net** is a high-performance .NET 10 wrapper for the [Iroh](https://iroh.computer/) networking stack. It brings the power of decentralized, peer-to-peer networking to the C# ecosystem with an easy-to-use API and robust Rust FFI bindings.

## 🚀 Features

- **Decentralized Connectivity**: Seamlessly connect nodes using Iroh's advanced NAT traversal and relaying.
- **High Performance**: Built on top of a core Rust implementation with zero-overhead FFI bindings.
- **Node-to-Node Messaging**: Low-latency communication between peers.
- **Native .NET 10 Integration**: Designed with modern C# features in mind.

## 🛠 Project Structure

The project is divided into two main layers:

- **`rust/`**: The core FFI layer. It uses `uniffi` to generate safe C# bindings for the Iroh protocol.
- **`dotnet/Iroh.Net/`**: The main C# library providing a high-level, idiomatic wrapper around the Rust core.
- **`dotnet/Iroh.Net.Ping/`**: An implementation of the Iroh Ping protocol.
- **`dotnet/Iroh.Net.Test/`**: Integration tests and example usage.

## 🏁 Getting Started

### Prerequisites

- [.NET 10 SDK](https://dotnet.microsoft.com/download/dotnet/10.0)
- [Rust](https://rustup.rs/) (to build the native components)

### Building

1. **Build the Rust core**:

   ```powershell
   cd rust
   cargo build --release
   ```

2. **Build the .NET solution**:

   ```powershell
   cd ../dotnet
   dotnet build
   ```

## 📖 Usage Example

```csharp
using Iroh.Net;

// Initialize an Iroh Node
var node = await IrohNode.StartAsync();
Console.WriteLine($"Node ID: {node.Id}");

// Ping another peer
var pong = await node.PingAsync(targetNodeId);
Console.WriteLine($"Latency: {pong.LatencyMs}ms");
```

## 🤝 Contributing

Contributions are welcome! Feel free to open issues or submit pull requests to help improve Iroh.Net.

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

---

Built with ❤️ for the decentralized web.

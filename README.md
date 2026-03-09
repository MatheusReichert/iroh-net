# ⚡ Iroh.Net

![Project Banner](banner.png)

> [!NOTE]
> **Educational Study**: This is a experimental project exploring Rust FFI bindings for .NET 10 using the Iroh networking stack.

## 🧪 Purpose

A simple test to bridge the [Iroh](https://iroh.computer/) networking stack with C# using `uniffi` and P/Invoke.

## � Structure

- **`rust/`**: Core FFI layer (Rust).
- **`dotnet/`**: C# wrapper and test client (.NET 10).

## 🛠 Quick Start

1. Build Rust: `cd rust; cargo build`
2. Run .NET: `cd dotnet; dotnet run --project Iroh.Net.Test`

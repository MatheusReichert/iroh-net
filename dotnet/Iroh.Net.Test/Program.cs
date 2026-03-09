using Iroh.Net.Ping;
using uniffi.iroh_dotnet_bindings;

// Mirror of iroh-ping's quickstart.rs
//
// Usage (two separate terminal windows):
//   Terminal 1 (receiver): dotnet run -- receiver
//   Terminal 2 (sender):   dotnet run -- sender   (then paste the addr printed by receiver)
//
// Or run the built-in integration test:
//   dotnet run -- test

static async Task RunReceiver()
{
    using var server = IrohPing.StartServer();

    var addr = server.GetAddr();
    var nodeId = server.GetNodeId();
    Console.WriteLine();
    Console.WriteLine("=== Option 1: Node ID only (short, works via relay) ===");
    Console.WriteLine(nodeId);
    Console.WriteLine();
    Console.WriteLine("=== Option 2: Full address JSON (direct + relay) ===");
    Console.WriteLine(new string('-', 72));
    Console.WriteLine(addr);
    Console.WriteLine(new string('-', 72));
    Console.WriteLine();
    Console.WriteLine("Press Ctrl+C to stop...");

    var cts = new CancellationTokenSource();
    Console.CancelKeyPress += (_, ev) => { ev.Cancel = true; cts.Cancel(); };

    try { await Task.Delay(Timeout.Infinite, cts.Token); }
    catch (OperationCanceledException) { }

    Console.WriteLine($"\nTotal pings received: {server.PingsReceived}");
}

static async Task RunSender()
{
    Console.Write("Paste the receiver address and press Enter: ");
    var addrJson = Console.ReadLine()?.Trim();
    if (string.IsNullOrEmpty(addrJson))
    {
        Console.WriteLine("No address provided.");
        return;
    }

    using var client = IrohPing.CreateClient();
    try
    {
        Console.WriteLine("Sending PING...");
        var rttMs = client.Ping(addrJson);
        Console.WriteLine($"PONG received! RTT = {rttMs} ms");
        Console.WriteLine($"Total pings sent: {client.PingsSent}");
    }
    catch (BindingException ex)
    {
        Console.WriteLine($"Ping failed: {ex.GetType().Name}: {ex.Message}");
    }
    catch (Exception ex)
    {
        Console.WriteLine($"Ping failed: {ex.Message}");
    }
    await Task.CompletedTask;
}

static async Task RunIntegrationTest()
{
    Console.WriteLine("=== Iroh Ping Integration Test ===");

    Console.WriteLine("[1] Starting ping server...");
    using var server = IrohPing.StartServer();
    var addr = server.GetAddr();
    Console.WriteLine($"    Server addr: {addr}");

    Console.WriteLine("[2] Creating ping client...");
    using var client = IrohPing.CreateClient();

    Console.WriteLine("[3] Sending PING #1...");
    var rtt1 = client.Ping(addr);
    Console.WriteLine($"    PONG! RTT = {rtt1} ms");

    Console.WriteLine("[4] Sending PING #2...");
    var rtt2 = client.Ping(addr);
    Console.WriteLine($"    PONG! RTT = {rtt2} ms");

    Console.WriteLine($"\nServer received: {server.PingsReceived} pings");
    Console.WriteLine($"Client sent:     {client.PingsSent} pings");

    if (server.PingsReceived == 2 && client.PingsSent == 2)
        Console.WriteLine("\n✓ Integration test PASSED");
    else
        Console.WriteLine("\n✗ Integration test FAILED");

    await Task.CompletedTask;
}

// ---- entry point ----
var cliArgs = Environment.GetCommandLineArgs().Skip(1).ToArray();
var mode = cliArgs.Length > 0 ? cliArgs[0] : "test";

switch (mode)
{
    case "receiver":
        await RunReceiver();
        break;
    case "sender":
        await RunSender();
        break;
    case "test":
    default:
        await RunIntegrationTest();
        break;
}

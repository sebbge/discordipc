use discordipc::{
    packet::{Opcode, Packet},
    Client,
};
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // === Build a client ===

    // Build your client instance (with your own application ID)
    // You can create one in https://discord.com/developers/applications
    let client = Client::new("1040989713202417714"); //<application_id>

    // Listen to "READY" event
    // The "READY" event is triggered when the client has successfully connected to Discord
    // and is ready to receive and send packets.
    client.on("READY", |client, _packet| {
        println!("Connected");
        // You will receive as arguments a reference to the client instance you created and the incoming Discord packet.

        // Once the client is connected, you can start interacting with Discord's IPC.

        // === Build a packet ===
        // A packet is built from an opcode and a payload.
        // The opcode establishes the kind of operation to be performed
        // The most common opcodes are (1)Frame and (3)Ping
        // Frame is used for most operations, while Ping is only used to ping Discord.
        let opcode = Opcode::Ping;
        // The payload contains the command data in JSON format in addition to a
        // unique nonce for indentifying the packet exchange.
        // You must listen to this nonce to receive a response
        let nonce = Packet::generate_nonce();
        let payload = json!({
            "nonce": nonce,
            "example_field": "ping"
        });

        // The payload of a Ping packet is optional, you can send an empty string if you want
        // However, you must include the "nonce" field if you want to handle the response
        let ping = Packet::new(opcode, payload);

        // === Listen for a response ===
        client.once(nonce, |_client, packet| {
            // If you receive this, the ping was successful.
            println!("Pong!");
            // The received packet has the opcode (4)Pong and has the same payload as the one sent before.
            println!("{:#?}", packet);
        });

        // === Send the packet ===
        // Once you set up the listener, you can now send your packet
        if let Err(e) = client.send(ping) {
            eprintln!("Couldn't send packet: {}", e)
        };
        // When a response is received, the listener will be triggered.
    });

    // Try to connect
    client.connect()?;

    std::io::stdin().read_line(&mut String::new()).unwrap();

    client.disconnect()?;

    Ok(())
}

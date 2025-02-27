use discord_ipc::{
    packet::{Incoming, Opcode, Packet},
    Client, Result,
};

fn main() -> Result<()> {
    // Build your client instance (with your own application ID)
    // You can create one in https://discord.com/developers/applications
    let mut client = Client::new("1040989713202417714");

    // === Setup listeners ===

    client.on("READY", |client, _packet| {
        // The "READY" event is triggered when the client has successfully connected to Discord
        // and is ready to receive and send packets.
        println!("Connected!");

        // === Build a packet ===
        let nonce = Packet::generate_nonce(); // Unique nonce to identify the packet exchange
                                              // You must listen for this nonce to receive a response

        let json_payload = serde_json::json!({
            "cmd": "SET_ACTIVITY",
            "args": {
                "pid": std::process::id(),
                "activity": ""
            },
            "nonce": nonce
        });
        let packet = Packet::new(Opcode::Frame, json_payload);

        // Listen for a response
        client.on(nonce, |_, packet| {
            // You can use packet.filter() to automatically search for errors in its payload.
            match packet.filter() {
                Incoming::Success(_packet) => {
                    println!("Activity has been set!");
                }
                Incoming::Failure(_packet, err_message) => {
                    println!("Couldn't set activity due to error: {:?}", err_message);
                }
            }
        });

        // Once you set up the listener, you can now send the activity packet.
        if let Err(e) = client.send(packet) {
            eprintln!("{}", e);
        };
        // When a response is received, the listener will be triggered.
    });

    // Try to connect
    client.connect()?;

    std::thread::sleep(std::time::Duration::from_secs(15));

    // Clear the activity
    let packet = Packet::new_activity(None, None);
    client.send(packet)?;
    println!("Activity cleared!");

    std::thread::sleep(std::time::Duration::from_secs(5));

    client.disconnect().ok();

    Ok(())
}

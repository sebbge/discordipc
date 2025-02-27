use discord_ipc::{
    activity::{Activity, Button, Secrets, Timestamps},
    packet::{Incoming, Packet},
    Client, Result,
};

fn main() -> Result<()> {
    // === Setup ===

    // Build your client instance (with your own application ID)
    // You can create one in https://discord.com/developers/applications
    let mut client = Client::new("1040989713202417714");

    // Listen to "READY" event
    client.on("READY", |client, _packet| {
        // The "READY" event is triggered when the client has successfully connected to Discord
        // and is ready to receive and send packets.
        println!("Connected!");

        // === Creating an activity ===

        // You can create activities this way... (recomended)
        let activity = Activity::new()
            .details("In Workspace: test")
            .state("Dealing with proc-macros")
            .timestamps(Timestamps::new().start_now())
            .button(Button::new("Get started!", "https://rustup.rs/"));

        // Or this way...
        let _activity = Activity {
            details: Some("In Workspace: test".to_string()),
            state: Some("Dealing with proc-macros".to_string()),
            timestamps: Some(Timestamps::new().start_now()),
            buttons: Some(vec![Button {
                label: "Get started!".to_string(),
                url: "https://rustup.rs/".to_string(),
            }]),
            secrets: Some(Secrets {
                join: Some("join_secret".to_string()),
                spectate: Some("spectate_secret".to_string()),
                match_: Some("match_secret".to_string()),
            }),
            ..Activity::default()
        };
        // Note that this method is more susceptible to errors as it skips structural checks.

        // === Build a packet ===
        let nonce = Packet::generate_nonce(); // Unique nonce for indentifying the packet exchange
                                              // You must listen to this nonce to receive answers

        // Build the activity packet by using Packet::new_activity()
        let packet = Packet::new_activity(Some(&activity), Some(&nonce));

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

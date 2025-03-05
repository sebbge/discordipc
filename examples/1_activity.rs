use discordipc::{
    activity::{Activity, Button, Secrets, Timestamps},
    packet::{Incoming, Packet},
    Client, Result,
};

fn main() -> Result<()> {
    let client = Client::new("1040989713202417714");

    // Listen to "READY" event
    client.on("READY", |client, _packet| {
        println!("Connected");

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

        // === Build the packet ===
        let nonce = Packet::generate_nonce(); // Unique nonce for indentifying the packet exchange

        // You can manually build the activity packet with Packet::new()
        // or you can use Packet::new_activity()
        let activity_packet = Packet::new_activity(Some(&activity), Some(&nonce));

        // === Listen for a response ===
        client.on(nonce, |client, packet| {
            // Setting up an activity is an operation that could fail,
            // so the packet payload may contain a success or an error.
            // You can use packet.filter() to automatically search for errors in its payload.
            match packet.filter() {
                Incoming::Success(_packet) => {
                    println!("Activity has been set!");

                    std::thread::sleep(std::time::Duration::from_secs(10));

                    if let Err(e) = client.send(Packet::new_activity(None, None)) {
                        eprintln!("Couldn't send packet: {}", e)
                    };
                    println!("Activity cleared!");
                }
                Incoming::Failure(_packet, err_message) => {
                    println!("Couldn't set activity due to error: {:?}", err_message);
                }
            }
        });

        // Once you set up the listener, you can now send the activity packet.
        if let Err(e) = client.send(activity_packet) {
            eprintln!("Couldn't send packet: {}", e)
        };
    });

    // Try to connect
    client.connect()?;

    std::io::stdin().read_line(&mut String::new()).unwrap();

    client.disconnect()?;

    Ok(())
}

use discordipc::{
    activity::{Activity, Timestamps},
    packet::{Opcode, Packet},
    Client, Result,
};

#[test]
fn main() -> Result<()> {
    let client = Client::new("<application_id>");

    client.set_workers(2); // Two threads executing callbacks

    client.on("READY", |client, _packet| {
        println!("Connected");

        let activity = Activity::new()
            .details("test")
            .timestamps(Timestamps::new().start_now());

        let nonce = Packet::generate_nonce();
        let activity_packet = Packet::new_activity(Some(&activity), Some(&nonce));
        client.once(nonce, |client, packet| match packet.filter() {
            Ok(_packet) => {
                println!("Activity has been set!");

                // During these eight seconds, no other callbacks could be executed
                // if there was only one worker
                std::thread::sleep(std::time::Duration::from_secs(8));

                if let Err(e) = client.send(Packet::new_activity(None, None)) {
                    eprintln!("Couldn't send packet: {}", e)
                };
                println!("Activity cleared!");
            }
            Err(e) => println!("Couldn't set activity due to error: {:?}", e.message),
        });

        if let Err(e) = client.send(activity_packet) {
            eprintln!("Couldn't send packet: {}", e)
        };
    });
    client.on(Opcode::Frame, |_, packet| {
        // Catch every FRAME operation
        println!("FRAME: {:#?}\n", packet.payload)
    });

    client.connect()?;
    std::io::stdin().read_line(&mut String::new()).unwrap();
    client.disconnect()?;

    Ok(())
}

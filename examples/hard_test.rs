use discord_ipc::{
    activity::Activity,
    packet::{Incoming, Packet},
    Client, Result,
};

fn main() -> Result<()> {
    let mut client = Client::new("1040989713202417714");

    client.on("READY", |client, _packet| {
        println!("Connected.");

        let initial_acitivity = Activity::new().details("test");
        let nonce = Packet::generate_nonce();
        let packet = Packet::new_activity(Some(&initial_acitivity), Some(&nonce));

        client.on(nonce, |_, packet| match packet.filter() {
            Incoming::Success(packet) => {
                println!("Success: {:#?}", packet);
            }
            Incoming::Failure(packet, _) => {
                println!("Failure: {:#?}", packet);
            }
        });

        client.send(packet.clone()).unwrap();
        client.send(packet.clone()).unwrap();
        client.send(packet.clone()).unwrap();
        client.send(packet.clone()).unwrap();
        client.send(packet.clone()).unwrap();
        client.send(packet.clone()).unwrap();
        client.send(packet.clone()).unwrap();
        client.send(packet.clone()).unwrap();
        client.send(packet.clone()).unwrap();
        client.send(packet.clone()).unwrap();
        client.send(packet.clone()).unwrap();
        client.send(packet.clone()).unwrap();
        client.send(packet.clone()).unwrap();
        client.send(packet.clone()).unwrap();
        client.send(packet.clone()).unwrap();
        client.send(packet.clone()).unwrap();
        client.send(packet.clone()).unwrap();
        client.send(packet.clone()).unwrap();
        client.send(packet.clone()).unwrap();
        client.send(packet.clone()).unwrap();
        client.send(packet.clone()).unwrap();
        client.send(packet.clone()).unwrap();
        client.send(packet.clone()).unwrap();
        client.send(packet.clone()).unwrap();
    });

    // Try to connect
    client.connect()?;

    std::thread::sleep(std::time::Duration::from_secs(5));

    client.disconnect()?;

    Ok(())
}

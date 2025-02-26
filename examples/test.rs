use discord_rp::{
    activity::{Activity, Party, Secrets},
    packet::{Incoming, Packet},
    Client, Sender,
};
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Build your client instance (with your own application ID)
    // You can create one in https://discord.com/developers/applications
    let mut client = Client::new("1040989713202417714");

    client.on("READY", |pipe, packet| {
        println!("Connected");

        let initial_acitivity = Activity::new()
            .details("Join test")
            .party(Party::new().size([3, 5]))
            .secrets(Secrets::new().join("golondrina"));

        let packet = Packet::new_activity(Some(&initial_acitivity), None);
        pipe.send(packet).unwrap();
    });

    client.on_nonce("123", |_pipe, packet| match packet.filter() {
        Incoming::Success(packet) => {
            println!("Received nonce 123: {}", packet);
        }
        Incoming::Error(packet, error_message) => {
            println!("Received nonce 123: {}", packet);
        }
    });

    // Try to connect...
    client.connect()?;
    println!("Sent handhsake");

    // let subscribe = json!({
    //     "cmd": "SUBSCRIBE",
    //     "args": {},
    //     "nonce": "123",
    //     "evt": "ACTIVITY_JOIN_REQUEST"
    // });
    // let packet = Packet::new(Opcode::Frame, subscribe);
    // client.send(packet)?;

    // println!("Sent subscribe");

    std::thread::sleep(std::time::Duration::from_secs(5));

    client.disconnect()?;

    Ok(())
}

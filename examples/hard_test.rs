use discord_rp::{activity::Activity, packet::Packet, Client, EventHandler, Result, Sender};

use std::{thread, time::Duration};

fn do_something(client: &mut Client) -> Result<()> {
    let mut handler = EventHandler::new();

    handler.on("READY", |pipe, _| {
        println!("Ready!");

        let initial_acitivity = Activity::new().details("test");
        let packet = Packet::new_activity(Some(&initial_acitivity), None);
        pipe.send(packet).unwrap();
    });
    client.handle(handler);

    // Try to connect...
    client.connect()?;
    println!("Sent handhsake");

    let initial_acitivity = Activity::new().details("test");
    let packet = Packet::new_activity(Some(&initial_acitivity), None);
    client.send(packet.clone())?;
    client.send(packet.clone())?;
    client.send(packet.clone())?;
    client.send(packet.clone())?;
    client.send(packet.clone())?;
    client.send(packet.clone())?;
    client.send(packet.clone())?;
    client.send(packet.clone())?;
    client.send(packet.clone())?;
    client.send(packet.clone())?;
    client.send(packet.clone())?;
    client.send(packet.clone())?;
    client.send(packet.clone())?;
    client.send(packet.clone())?;
    client.send(packet.clone())?;
    client.send(packet.clone())?;
    client.send(packet.clone())?;
    client.send(packet.clone())?;
    client.send(packet.clone())?;
    client.send(packet.clone())?;
    client.send(packet.clone())?;
    client.send(packet.clone())?;
    client.send(packet.clone())?;
    client.send(packet.clone())?;

    println!("Sent ping");

    thread::sleep(Duration::from_secs(20));

    Ok(())
}

fn main() -> Result<()> {
    // Build your client instance (with your own application ID)
    // You can create one in https://discord.com/developers/applications
    let mut client = Client::new("1040989713202417714");

    match do_something(&mut client) {
        Ok(_) => {}
        Err(e) => {
            println!("Error: {}", e)
        }
    }
    client.disconnect()?;
    Ok(())
}

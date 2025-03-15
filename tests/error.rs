use discordipc::{
    activity::{Activity, Button},
    packet::{Opcode, Packet},
    Client, Result,
};

#[test]
fn main() -> Result<()> {
    let client = Client::new("<application_id>");

    // Error responses always are "ERROR" events.
    client.on("ERROR", |_, _| println!("An error occurred"));
    client.on("READY", |client, _packet| {
        println!("\nConnected.\n");

        let initial_acitivity = Activity::new().details("test");
        let packet = Packet::new_activity(Some(&initial_acitivity), None);

        // A bad URI in a button causes an error response from Discord.
        let bad_activity = Activity::new().button(Button::new("test", "bad_uri"));
        let bad_packet = Packet::new_activity(Some(&bad_activity), None);

        client.on(Opcode::Frame, |_, packet| match packet.filter() {
            Ok(packet) => println!("Success: {:#?}\n", packet),
            Err(e) => println!("Failure: {:#?}\n", e.message),
        });

        client.send(packet).unwrap();
        client.send(bad_packet).unwrap();
    });

    client.connect()?;
    std::io::stdin().read_line(&mut String::new()).unwrap();
    client.disconnect()?;

    Ok(())
}

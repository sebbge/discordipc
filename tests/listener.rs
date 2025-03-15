use discordipc::{
    packet::{Opcode, Packet},
    Client, Result,
};
use serde_json::json;

#[test]
fn test() -> Result<()> {
    let client = Client::new("<application_id>");

    client.on("READY", |client, _| {
        println!("Connected");

        let ping = Packet::new(Opcode::Ping, json!({"nonce": "pong"}));
        client.on(Opcode::Pong, |_, _| {
            println!("Every time: Pong!");
        });
        client.once("pong", |_, _| {
            println!("Once: Pong!");
        });

        client.send(ping.clone()).ok();
        client.send(ping).ok();
    });

    client.connect()?;
    std::io::stdin().read_line(&mut String::new()).unwrap();
    client.disconnect()?;

    Ok(())
}

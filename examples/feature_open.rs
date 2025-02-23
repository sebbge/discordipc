use discord_rp::{activity::Activity, Client, Opcode};
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = Client::new("1040989713202417714");

    let message = json!({
        "cmd": "SET_ACTIVITY",
        "args": {
            "pid": std::process::id(),
            "activity": Activity::new().details("test")
        },
        "nonce": uuid::Uuid::new_v4().to_string()
    });

    client.ipc_dispatch(Opcode::Frame, message)?;

    Ok(())
}

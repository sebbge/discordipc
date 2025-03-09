//! This is the simplest way to use the crate with `Client::new_simple()`.
//! It does not rely on event listeners and provides a straightforward usage example.
//! If you need more advanced usage with event listeners, check out the other examples.

use discordipc::{
    activity::Activity,
    packet::{Packet, Response},
    Client,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // === Build a client ===

    // Build your client instance (with your own application ID)
    // You can create one in https://discord.com/developers/applications
    let client = Client::new_simple("1040989713202417714");

    // `connect_and_wait()` is a blocking method that sends a connection request,
    // waits for a direct response, and returns the response packet.
    let connection_response = client.connect_and_wait()?;

    // You can use `filter()` in any packet to search for an error response.
    match connection_response.filter() {
        Response::Success(_packet) => {
            println!("Connected")
        }
        Response::Failure(_packet, err_message) => {
            eprintln!("Couldn't connect to Discord: {}", err_message)
        }
    }

    // === Set an activity ===
    let activity = Activity::new().details("Simple activity");

    // Build an activity packet.
    // The first argument can be either `Some(&activity)` to set an activity, or `None` to clear it.
    // The second argument is a nonce used to identify a packet exchange, but it's not needed here,
    // since `send_and_wait()` already waits for a direct response.
    let packet = Packet::new_activity(Some(&activity), None);

    // You can use `filter()` in `send_and_wait()` as it returns a packet
    match client.send_and_wait(packet)?.filter() {
        Response::Success(_packet) => {
            println!("Activity has been set!")
        }
        Response::Failure(_packet, err_message) => {
            eprintln!("Couldn't set activity: {}", err_message)
        }
    };

    std::thread::sleep(std::time::Duration::from_secs(10));

    // === Clear the activity ===
    let packet = Packet::new_activity(None, None);
    match client.send_and_wait(packet)?.filter() {
        Response::Success(_packet) => {
            println!("Activity has been cleared!")
        }
        Response::Failure(_packet, err_message) => {
            eprintln!("Couldn't clear activity: {}", err_message)
        }
    };

    std::io::stdin().read_line(&mut String::new()).unwrap();

    client.disconnect()?;
    println!("Disconnected");

    Ok(())
}

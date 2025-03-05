use discordipc::{
    activity::{Activity, ActivityType, Button, Party, Timestamps},
    packet::{Opcode, Packet},
};

fn main() -> discordipc::Result<()> {
    let client = discordipc::Client::new("1040989713202417714");

    let received = client.connect_and_wait()?;
    println!("received: {:#?}", received);

    return Ok(());
    client.on("READY", |client, _| {
        let activity = Activity::new()
            .kind(ActivityType::Watching)
            .details("movie_title")
            .state("In Watch Party")
            .timestamps(Timestamps::new().start_now())
            .party(Party::new().current_size(3).max_size(5))
            .button(Button::new("IMDb", "https://www.imdb.com/example"))
            .button(Button::new("Join watch party!", "https://example.com/"));

        // Set the activity
        let nonce = Packet::generate_nonce();
        let packet = Packet::new_activity(Some(&activity), Some(&nonce));
        client.once(nonce, |client, _| {
            println!("Activity set!");

            std::thread::sleep(std::time::Duration::from_secs(10));

            let packet = Packet::new_activity(None, None);
            client.send(packet).ok();
            println!("Activity cleared!");
        });
        client.send(packet).ok();
        std::io::stdin().read_line(&mut String::new()).unwrap();

        client.disconnect().ok();
    });

    client.connect()?;

    Ok(())
}

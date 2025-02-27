use discord_ipc::{
    activity::{Activity, ActivityType, Button, Party, Timestamps},
    packet::Packet,
};

fn main() -> discord_ipc::Result<()> {
    let mut client = discord_ipc::Client::new("<application_id>");

    client.connect()?;

    // Create your activity
    let activity = Activity::new()
        .kind(ActivityType::Watching)
        .details("movie_title")
        .state("In Watch Party")
        .timestamps(Timestamps::new().start_now())
        .party(Party::new().current_size(3).max_size(5))
        .button(Button::new("IMDb", "https://www.imdb.com/example"))
        .button(Button::new("Join watch party!", "https://example.com/"));

    // Set the activity
    let packet = Packet::new_activity(Some(&activity), None);
    client.send(packet)?;
    println!("Activity set!");

    std::thread::sleep(std::time::Duration::from_secs(10));

    // Clear the activity
    let packet = Packet::new_activity(None, None);
    client.send(packet)?;
    println!("Activity cleared!");

    client.disconnect()?;

    Ok(())
}

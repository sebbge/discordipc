use discord_rp::{
    activity::{Activity, Button, Secrets, Timestamps},
    Client, Result,
};

fn main() -> Result<()> {
    // Build your client instance (with your own application ID)
    // You can create one in https://discord.com/developers/applications
    let mut client = Client::new("1040989713202417714");

    // Try to connect...
    client.connect()?;

    // Create a new custom activity:

    // You can create activities this way... (recomended)
    let activity = Activity::new()
        .details("In Workspace: test")
        .state("Dealing with proc-macros")
        .timestamps(Timestamps::new().start_now())
        .button(Button::new("Get started!", "https://rustup.rs/"));

    // Or this way...
    let _activity = Activity {
        details: Some("In Workspace: test".to_string()),
        state: Some("Dealing with proc-macros".to_string()),
        timestamps: Some(Timestamps::new().start_now()),
        buttons: Some(vec![Button {
            label: "Get started!".to_string(),
            url: "https://rustup.rs/".to_string(),
        }]),
        secrets: Some(Secrets {
            join: Some("join_secret".to_string()),
            spectate: Some("spectate_secret".to_string()),
            match_: Some("match_secret".to_string()),
        }),
        ..Activity::default()
    };
    // Note that this method is more susceptible to errors as it skips structural checks.

    // Set the activity
    client.set_activity(Some(&activity))?;
    println!("Activity set!");

    std::thread::sleep(std::time::Duration::from_secs(15));

    // Clear the activity
    client.set_activity(None)?;
    println!("Activity cleared!");

    std::thread::sleep(std::time::Duration::from_secs(5));

    client.disconnect().ok();

    Ok(())
}

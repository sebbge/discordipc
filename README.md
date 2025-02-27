# Discord IPC
discord_ipc is a Rust library that enables connection and interaction with Discord's IPC, allowing you to set custom activities for your project.

## Usage
```rust
use discord_ipc::{
    activity::{Activity, ActivityType},
    Client,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = Client::new("<application_id>");

    client.connect()?;

    let activity = Activity::new()
        .kind(ActivityType::Playing)
        .details("Some activity")
        .state("Some state");

    client.set_activity(Some(&activity))?;

    std::thread::sleep(std::time::Duration::from_secs(15));

    client.disconnect()?;

    Ok(())
}
```

## Installation
Add the following to your `Cargo.toml`:
```toml
[dependencies]
discord_ipc = "0.1.0"
```

Or run:
```shell
cargo install discord_ipc
```

## Cargo Features
- `open` Enables direct access to the ipc_dispatch and ipc_receive methods, allowing you to implement your custom IPC logic.


## Examples
All usage examples are located in the examples folder. You can run an example by executing:

```shell
cargo run --example example_name
```
Replace `example_name` with the name of the example file you wish to try.

## 🤝 Contributing
This is a small project and all contributions are widely appreciated! Any help whether it's improving the documentation, fixing bugs, adding new features, or sharing ideas is welcome. Here's how you can contribute:

### How to Contribute
1. **Fork the repository**: Start by forking the repository to your GitHub account.
2. **Clone the repository**: Clone your fork to your local machine.
    ```shell
    git clone https://github.com/<your-username>/<repository>.git
    cd <repository>
    ```
3. **Make changes**: Create a new branch, then implement your improvements or fixes.
   ```bash
   git checkout -b your-branch-name
   ```
4. **Commit changes**: When you're ready, commit your changes with a clear message.
   ```bash
    git commit -m "Describe your changes"
   ```
5. **Push your modifications**: Push your changes to your fork's branch.
   ```bash
   git push origin your-branch-name
   ```
6. **Submit a Pull Request**: Lastly, open a pull request with an explanation of your changes.

# 
### Don’t forget to leave a ⭐ if you find the project useful!
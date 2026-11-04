[![Crates.io](https://img.shields.io/crates/v/discordipc)](https://crates.io/crates/discordipc)
[![Docs.rs](https://img.shields.io/docsrs/discordipc)](https://docs.rs/discordipc)
[![CI](https://github.com/bllexz/discordipc/actions/workflows/ci.yml/badge.svg)](https://github.com/bllexz/discordipc/actions/workflows/ci.yml)
![License](https://img.shields.io/crates/l/discordipc)

# Discord IPC

`discordipc` is a Rust library that enables connection and interaction with Discord's IPC, allowing you to set custom activities for your project.

![Rich Presence example](docs/example_party.png)

## Installation

```shell
cargo add discordipc
```

## Features

- **Rich Presence**: set custom activities, statuses, and more.
- **Event listeners**: handle Discord responses with `on` / `once` callbacks.
- **Custom packets**: send any IPC packet for advanced interactions.

## Platform support

| Platform | Transport |
|---|---|
| Windows | Named pipe `\\.\pipe\discord-ipc-{0..9}` |
| Linux / macOS | Unix socket in `$XDG_RUNTIME_DIR` or `$TMPDIR` (Flatpak and Snap paths included) |

## Basic usage

```rust
use discordipc::{activity::Activity, packet::Packet, Client};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new_simple("<application_id>");

    client.connect_and_wait()?.filter()?;

    let activity = Activity::new().details("Some activity");
    let activity_packet = Packet::new_activity(Some(&activity), None);

    match client.send_and_wait(activity_packet)?.filter() {
        Ok(_packet) => println!("Activity has been set!"),
        Err(e) => println!("Couldn't set activity: {}", e),
    }

    println!("Press ENTER to exit...");
    std::io::stdin().read_line(&mut String::new()).unwrap();
    client.disconnect()?;
    println!("Disconnected");

    Ok(())
}
```

## Examples

| Example | Shows |
|---|---|
| `00_simple` | Simple client: connect, set an activity, disconnect |
| `01_basics` | Full client: `READY` event and building packets |
| `02_activity` | Building a complete activity and sending it with a nonce |
| `03_listener` | Recurring (`on`) vs one-time (`once`) callbacks |
| `04_workers` | Running callbacks on several worker threads |
| `05_error_response` | Handling error responses from Discord |

```shell
cargo run --example <example_name>
```

## License

Licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.

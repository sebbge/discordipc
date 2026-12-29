[![Crates.io](https://img.shields.io/crates/v/discordipc)](https://crates.io/crates/discordipc)
[![Docs.rs](https://img.shields.io/docsrs/discordipc)](https://docs.rs/discordipc)
[![CI](https://github.com/sebbge/discordipc/actions/workflows/ci.yml/badge.svg)](https://github.com/sebbge/discordipc/actions/workflows/ci.yml)
![License](https://img.shields.io/crates/l/discordipc)

# discordipc

Discord Rich Presence for Rust. It shows what your app is doing on the user's Discord profile.

![Discord Rich Presence example](https://raw.githubusercontent.com/sebbge/discordipc/v0.1.2/docs/example_party.png)

It talks to the Discord desktop app through its local IPC (RPC), so there is no async runtime or SDK to set up.

```shell
cargo add discordipc
```

## Example

Create an application in the [Discord Developer Portal](https://discord.com/developers/applications) and copy its ID.
Users will see its name as the title.

```rust,no_run
use discordipc::{activity::Activity, packet::Packet, Client};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new_simple("<application_id>");
    client.connect_and_wait()?.filter()?;

    let activity = Activity::new().details("Editing a project").state("main.rs");
    let packet = Packet::new_activity(Some(&activity), None);
    client.send_and_wait(packet)?.filter()?;

    std::io::stdin().read_line(&mut String::new())?; // shown while the connection is open
    Ok(())
}
```

`filter()` turns a rejection into an error with Discord's own reason, like `(4000) "Invalid Client ID"`.

`Client::new` also listens in the background, and `on` / `once` run a callback when an event or a reply arrives.

## Platform support

| Platform | Transport |
|---|---|
| Windows | Named pipe `\\.\pipe\discord-ipc-{0..9}` |
| Linux / macOS | Unix socket in `$XDG_RUNTIME_DIR` or `$TMPDIR` (Flatpak and Snap paths included) |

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

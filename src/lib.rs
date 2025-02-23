pub mod activity;
mod error;
mod opcode;

pub use error::Error;

use serde_json::{json, Value};
use std::io::{Read, Write};

#[cfg(windows)]
use std::fs::{File, OpenOptions};
#[cfg(unix)]
use std::{env, net::Shutdown, os::unix::net::UnixStream, path::PathBuf};

pub type Result<T> = std::result::Result<T, Error>;

const MAX_PAYLOAD_SIZE: u32 = 2048; //2KB

/// A client for interacting with Discord's IPC (Inter-Process Communication).
///
/// ## Platform-Specific Behavior
/// - On **Windows**, the connection is established using a named pipe (`File`).
/// - On **Unix-based systems**, the connection is handled via a Unix domain socket (`UnixStream`).
///
/// ## Methods
/// - [`Client::new`] - Creates a new client instance.
/// - [`Client::connect`] - Establishes the IPC connection.
/// - [`Client::disconnect`] - Closes the IPC connection.
/// - [`Client::check_connection`] - Checks if the connection to Discord IPC is still active.
/// - [`Client::set_activity`] - Sets or updates the user's current activity in Discord.
pub struct Client {
    client_id: String,

    #[cfg(windows)]
    pipe: Option<File>,

    #[cfg(unix)]
    pipe: Option<UnixStream>,
}
impl Client {
    /// Creates a new instance of `Client` with the specified client ID.
    ///
    /// This is the starting point for interacting with Discord's IPC.
    ///
    /// ## Example
    /// ```rust
    /// use discord_rp::Client;
    ///
    /// fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let mut client = Client::new("<application_id>");
    ///
    ///     client.connect()?;
    ///
    ///     Ok(())
    /// }
    /// ```
    pub fn new(client_id: impl Into<String>) -> Self {
        Self {
            client_id: client_id.into(),
            pipe: None,
        }
    }

    /// Attempts to establish a connection to Discord's IPC.
    ///
    /// The implementation is different depending on the platform and the installation method
    ///
    /// ## Errors
    /// This function returns an error in the following cases:
    /// - **NoAvailablePipes**: No valid IPC pipe or socket was found.
    /// - **IoError**: An I/O error occurred while sending/receiving data.
    /// - **DecodeError**: The handshake response is malformed, incomplete, or could not be decoded.
    /// - **BadResponse**: The handshake payload contains an error field from Discord.
    /// - **HandshakeRejected**: Discord rejected the handshake request.
    ///
    /// ## Example
    /// ```rust
    /// use discord_rp::Client;
    ///
    /// fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let mut client = Client::new("<application_id>");
    ///
    ///     client.connect()?;
    ///
    ///     Ok(())
    /// }
    /// ```
    pub fn connect(&mut self) -> Result<()> {
        #[cfg(windows)]
        {
            self.pipe = (0..10).find_map(|i| {
                let pipe = format!(r"\\.\pipe\discord-ipc-{}", i);
                OpenOptions::new().read(true).write(true).open(&pipe).ok()
            });
        }

        #[cfg(unix)]
        {
            let runtime_dir = env::var_os("XDG_RUNTIME_DIR")
                .or(env::var_os("TMPDIR"))
                .map(PathBuf::from)
                .unwrap_or(env::temp_dir());

            // IPC path depends on the installation method
            let possible_dirs = [
                runtime_dir.clone(),
                runtime_dir.join("app").join("com.discordapp.Discord"),
                runtime_dir.join("snap.discord"),
            ];

            self.pipe = (0..10).find_map(|i| {
                possible_dirs.iter().find_map(|dir| {
                    let socket_path = dir.join(format!("discord-ipc-{}", i));
                    UnixStream::connect(socket_path).ok()
                })
            });
        }

        self.pipe.as_ref().ok_or(Error::NoAvailablePipes)?;

        let handshake = json!({
            "v": 1,
            "client_id": self.client_id
        });
        self.dispatch(Opcode::Handhsake, handshake)?;

        let (_, payload) = self.receive()?;
        if payload.get("evt") != Some(&Value::from("READY")) {
            return Err(Error::HandshakeRejected(payload.to_string()));
        }

        Ok(())
    }

    /// Closes the Discord IPC connection.
    ///
    /// This ensures that any pending data is flushed and the connection is properly closed.
    /// On Unix-like systems, it also shuts down the socket for both reading and writing.
    ///
    /// ## Errors
    /// This function returns an error in the following cases:
    /// - **NoPipe**: No active IPC connection exists.
    /// - **IoError**: An I/O error occurred while flushing or shutting down the connection.
    ///
    /// ## Example
    /// ```rust
    /// use discord_rp::Client;
    ///
    /// fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let mut client = Client::new("<application_id>");
    ///
    ///     client.connect()?;
    ///
    ///     client.disconnect()?;
    ///
    ///     Ok(())
    /// }
    /// ```
    pub fn disconnect(&mut self) -> Result<()> {
        let mut pipe = self.pipe.take().ok_or(Error::NoPipe)?;

        pipe.flush()?;
        #[cfg(unix)]
        pipe.shutdown(Shutdown::Both)?;
        drop(pipe);

        Ok(())
    }

    /// Builds an IPC message following Discord's protocol and writes it to the active IPC pipe.
    ///
    /// ## Errors
    /// This function can return an error in the following cases:
    /// - **NoPipe**: No active IPC connection exists.
    /// - **IoError**: An I/O error occurred while writing into the IPC pipe.
    fn dispatch(&mut self, opcode: impl Into<u32>, json_payload: Value) -> Result<()> {
        let pipe = self.pipe.as_mut().ok_or(Error::NoPipe)?;

        let payload = json_payload.to_string();
        let payload_len = payload.len() as u32;

        let mut header = [0u8; 8];
        header[..4].copy_from_slice(&opcode.into().to_le_bytes());
        header[4..8].copy_from_slice(&payload_len.to_le_bytes());

        pipe.write_all(&header)?;
        pipe.write_all(payload.as_bytes())?;
        pipe.flush()?;

        Ok(())
    }

    /// Receives and decodes a message from the Discord IPC connection, checking for errors in its payload.
    ///
    /// ## Errors
    /// This function returns an error in the following cases:
    /// - **NoPipe**: No active IPC connection exists.
    /// - **IoError**: An I/O error occurred while reading from the pipe.
    /// - **DecodeError**: The response is malformed, incomplete, or cannot be decoded.
    /// - **BadResponse**: The payload contains an error field from Discord.
    fn receive(&mut self) -> Result<(u32, Value)> {
        let pipe = self.pipe.as_mut().ok_or(Error::NoPipe)?;

        let mut header = [0u8; 8];
        pipe.read_exact(&mut header)?;

        let (opcode, payload_len) = Self::decode(&header)?;

        let mut payload = vec![0u8; payload_len as usize];
        pipe.read_exact(&mut payload)?;

        let payload_str = String::from_utf8(payload)
            .map_err(|e| Error::DecodeError(format!("Invalid UTF-8 received: {}", e)))?;

        let payload = serde_json::from_str::<Value>(&payload_str)
            .map_err(|e| Error::DecodeError(format!("Invalid JSON received: {}", e)))?;

        Self::check_for_errors(&payload)?;

        Ok((opcode, payload))
    }

    /// Decodes a Discord IPC response header.
    ///
    /// ## Errors
    /// - **DecodeError**: If the header is malformed, incomplete, or cannot be decoded.
    fn decode(header: &[u8; 8]) -> Result<(u32, u32)> {
        let opcode = u32::from_le_bytes(
            header[0..4]
                .try_into()
                .map_err(|_| Error::DecodeError("Invalid header length".to_string()))?,
        );

        let payload_len = u32::from_le_bytes(
            header[4..8]
                .try_into()
                .map_err(|_| Error::DecodeError("Invalid payload length".to_string()))?,
        );

        if payload_len > MAX_PAYLOAD_SIZE {
            return Err(Error::DecodeError(format!(
                "Payload exceeds {} bytes: {}",
                MAX_PAYLOAD_SIZE, payload_len
            )));
        }

        Ok((opcode, payload_len))
    }

    /// Checks for errors in a Discord IPC response payload.
    ///
    /// ## Errors
    /// - **BadResponse**: If the payload contains an error field from Discord.
    fn check_for_errors(payload: &Value) -> Result<()> {
        let get_err_message = |v: &serde_json::Value| -> Option<String> {
            let code = v.get("code")?;
            let message = v.get("message")?;
            Some(format!("({}) {}", code, message))
        };

        if payload.get("evt") == Some(&serde_json::Value::from("ERROR")) {
            if let Some(data) = payload.get("data") {
                if let Some(error_message) = get_err_message(data) {
                    return Err(Error::BadResponse(error_message));
                }
            }
        }

        if let Some(error_message) = get_err_message(payload) {
            return Err(Error::BadResponse(error_message));
        }

        Ok(())
    }

    /// Checks if the connection to Discord IPC is still active.
    ///
    /// This method sends a "ping" message to Discord and waits for a response.
    /// If the connection is active and Discord responds, the method returns `Ok(())`.
    ///
    /// ## Errors
    /// This function returns an error in the following cases:
    /// - **NoPipe**: No active IPC connection exists.
    /// - **IoError**: An I/O error occurred while sending/receiving data.
    /// - **DecodeError**: If the response is malformed, incomplete, or cannot be decoded.
    /// - **BadResponse**: The payload contains an error field from Discord.
    ///
    /// ## Example
    /// ```rust
    /// use discord_rp::Client;
    ///
    ///
    /// fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let mut client = Client::new("<application_id>");
    ///
    ///     client.connect()?;
    ///
    ///     if let Err(e) = client.check_connection() {
    ///         eprintln!("Connection check failed: {}", e);
    ///     } else {
    ///         println!("Connection is active!");
    ///     }
    ///
    ///     Ok(())
    /// }
    /// ```
    pub fn check_connection(&mut self) -> Result<()> {
        self.dispatch(Opcode::Ping, Value::from("ping"))?;
        self.receive()?;

        Ok(())
    }

    /// Sets or updates the user's current activity in Discord.
    ///
    /// ## Errors
    /// This function returns an error in the following cases:
    /// - **NoPipe**: No active IPC connection exists.
    /// - **IoError**: An I/O error occurred while sending/receiving data.
    /// - **DecodeError**: If the response is malformed, incomplete, or cannot be decoded.
    /// - **BadResponse**: The payload contains an error field from Discord.
    ///
    /// ## Example
    /// ```rust
    /// use discord_rp::{activity::Activity, Client};
    ///
    /// fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let mut client = Client::new("<application_id>");
    ///
    ///     client.connect()?;
    ///
    ///     let activity = Activity::new()
    ///         .details("foo")
    ///         .state("bar");
    ///
    ///     client.set_activity(Some(&activity))?;
    ///
    ///     Ok(())
    /// }
    /// ```
    pub fn set_activity(&mut self, activity: Option<&activity::Activity>) -> Result<()> {
        let new_activity = json!({
            "cmd": "SET_ACTIVITY",
            "args": {
                "pid": std::process::id(),
                "activity": activity
            },
            "nonce": uuid::Uuid::new_v4().to_string()
        });
        println!("activity sent: {}", &new_activity);

        self.dispatch(Opcode::Frame, new_activity)?;
        self.receive()?;

        Ok(())
    }
}

#[cfg(feature = "open")]
pub use opcode::Opcode;
#[cfg(feature = "open")]
impl Client {
    /// Builds an IPC message following Discord's protocol and writes it to the active IPC pipe.
    ///
    /// ## Errors
    /// This function can return an error in the following cases:
    /// - **NoPipe**: No active IPC connection exists.
    /// - **IoError**: An I/O error occurred while writing into the IPC pipe.
    pub fn ipc_dispatch(&mut self, opcode: impl Into<u32>, json_payload: Value) -> Result<()> {
        self.dispatch(opcode, json_payload)
    }

    /// Receives and decodes a message from the Discord IPC connection, checking for errors in its payload.
    ///
    /// ## Errors
    /// This function returns an error in the following cases:
    /// - **NoPipe**: No active IPC connection exists.
    /// - **IoError**: An I/O error occurred while reading from the pipe.
    /// - **DecodeError**: The response is malformed, incomplete, or cannot be decoded.
    /// - **BadResponse**: The payload contains an error field from Discord.
    pub fn ipc_receive(&mut self) -> Result<(u32, Value)> {
        self.receive()
    }

    /// Decodes a Discord IPC response header.
    ///
    /// ## Errors
    /// - **DecodeError**: If the header is malformed, incomplete, or cannot be decoded.
    pub fn decode_header(header: &[u8; 8]) -> Result<(u32, u32)> {
        Self::decode(header)
    }

    /// Checks for errors in a Discord IPC response payload.
    ///
    /// ## Errors
    /// - **BadResponse**: If the payload contains an error field from Discord.
    pub fn verify_payload(payload: &Value) -> Result<()> {
        Self::check_for_errors(payload)
    }
}

mod client;
mod entities;
mod error;

// Public
pub use entities::activity;
pub use entities::packet;
pub use error::Error;
pub type Result<T> = std::result::Result<T, Error>;

// Private
use client::{CallbackFn, InnerClient};
use packet::Packet;
use std::sync::Arc;

/// A client for interacting with Discord's IPC (Inter-Process Communication).
///
/// ## Platform-Specific Behavior
/// - On **Windows**, the connection is established using a named pipe (`File`).
/// - On **Unix-based systems**, the connection is handled via a Unix domain socket (`UnixStream`).
///
/// ## Methods
/// - [`Client::new`] - Creates a new client instance.
/// - [`Client::set_workers`] - Establishes the number of threads handling callbacks (default to 1)
/// - [`Client::connect`] - Establishes the IPC connection and starts listening for incoming messages.
/// - [`Client::disconnect`] - Closes the IPC connection and stops listening for messages.
/// - [`Client::send`] - Sends a packet to Discord.
/// - [`Client::on`] - Sets up a callback for an event or a nonce.
/// - [`Client::once`] - Sets up a one-time callback for an event or a nonce.
pub struct Client(Arc<InnerClient>);
impl Client {
    pub fn new(client_id: impl Into<String>) -> Self {
        Self(Arc::new(InnerClient::new(client_id)))
    }

    pub fn set_workers(&self, num_threads: usize) {
        self.0.set_workers(num_threads)
    }

    pub fn connect(&self) -> Result<()> {
        self.0.connect(Arc::clone(&self.0))
    }

    pub fn connect_and_wait(&self) -> Result<Packet> {
        self.0.connect_and_wait(Arc::clone(&self.0))
    }

    pub fn send(&self, packet: Packet) -> Result<()> {
        self.0.send(packet)
    }

    pub fn send_and_wait(&self, packet: Packet) -> Result<Packet> {
        self.0.send_and_wait(packet)
    }

    pub fn disconnect(&self) -> Result<()> {
        self.0.disconnect()
    }

    /* Event register */
    pub fn on(&self, id: impl Into<String>, callback: impl CallbackFn) {
        self.0.on(id, callback)
    }

    pub fn once(&self, id: impl Into<String>, callback: impl CallbackFn) {
        self.0.once(id, callback)
    }
}

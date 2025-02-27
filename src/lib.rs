mod client;
mod entities;
mod error;
mod event_handler;

// Public
pub use entities::activity;
pub use entities::packet;
pub use error::Error;
pub type Result<T> = std::result::Result<T, Error>;

// Private traits
use event_handler::CallbackFn;

use std::sync::Arc;

pub struct Client(Arc<client::InnerClient>);
impl Client {
    pub fn new(client_id: impl Into<String>) -> Self {
        Self(Arc::new(client::InnerClient::new(client_id)))
    }

    /* Event register */
    pub fn on(&self, evt: impl Into<String>, callback: impl CallbackFn) {
        self.0.on(evt, callback)
    }

    pub fn once(&mut self, evt: impl Into<String>, callback: impl CallbackFn) {
        self.0.once(evt, callback)
    }

    //

    pub fn connect(&mut self) -> Result<()> {
        let shared = Arc::clone(&self.0);

        self.0.connect(shared)
    }

    pub fn disconnect(&mut self) -> Result<()> {
        self.0.disconnect()
    }

    pub fn send(&mut self, packet: packet::Packet) -> Result<()> {
        self.0.send(packet)
    }

    pub fn check_connection(&mut self) -> Result<()> {
        self.0.check_connection()
    }
}

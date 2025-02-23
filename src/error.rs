use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Error, Serialize, Deserialize, Debug)]
pub enum Error {
    #[error("Couldn't connect to Discord: No available pipes")]
    NoAvailablePipes,

    #[error("IPC is not connected or the pipe was destroyed")]
    NoPipe,

    #[error("Decode error: {0}")]
    DecodeError(String),

    #[error("Bad response: {0}")]
    BadResponse(String),

    #[error("Couldn't connect to Discord: Handshake rejected: {0}")]
    HandshakeRejected(String),

    #[error("I/O Error: {0}")]
    IoError(String),
}
impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::IoError(e.to_string())
    }
}

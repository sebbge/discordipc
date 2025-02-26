use serde::Serialize;
use thiserror::Error;

#[derive(Error, Serialize, Debug)]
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
    IoError(
        #[serde(serialize_with = "serialize_io_error")]
        #[from]
        std::io::Error,
    ),
}

fn serialize_io_error<S>(e: &std::io::Error, serializer: S) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    serializer.serialize_str(&e.to_string())
}

impl Error {
    pub fn is_io_would_block(&self) -> bool {
        if let Error::IoError(io_err) = self {
            io_err.kind() == std::io::ErrorKind::WouldBlock
        } else {
            false
        }
    }

    pub fn is_io_broken_pipe(&self) -> bool {
        if let Error::IoError(io_err) = self {
            io_err.kind() == std::io::ErrorKind::BrokenPipe
        } else {
            false
        }
    }
}

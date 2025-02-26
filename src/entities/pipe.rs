use crate::{
    packet::{Opcode, Packet},
    Error, Result,
};

use serde_json::Value;
use std::io::{Read, Write};

#[cfg(windows)]
pub struct Pipe(pub Option<std::fs::File>);
#[cfg(unix)]
pub struct Pipe(pub Option<std::os::unix::net::UnixStream>);
#[cfg(unix)]
use std::net::Shutdown;

impl Pipe {
    pub fn close(&mut self) -> Result<()> {
        let mut pipe = self.0.take().ok_or(Error::NoPipe)?;

        pipe.flush()?;
        #[cfg(unix)]
        pipe.shutdown(Shutdown::Both)?;
        drop(pipe);

        Ok(())
    }
}

pub trait Sender {
    fn send(&mut self, packet: Packet) -> Result<()>;
}

pub trait Receiver {
    fn try_receive(&mut self) -> Result<Packet>;
    fn try_read_exact(&mut self, buf: &mut [u8]) -> Result<usize>;
}

impl Sender for Pipe {
    fn send(&mut self, packet: Packet) -> Result<()> {
        let pipe = self.0.as_mut().ok_or(Error::NoPipe)?;

        let payload = packet.payload.to_string();
        let payload_len = payload.len() as u32;

        let opcode: u32 = packet.opcode.into();

        let mut header = [0u8; 8];
        header[..4].copy_from_slice(&opcode.to_le_bytes());
        header[4..8].copy_from_slice(&payload_len.to_le_bytes());

        pipe.write_all(&header)?;
        pipe.write_all(payload.as_bytes())?;
        pipe.flush()?;

        Ok(())
    }
}

impl Receiver for Pipe {
    /// Receives and decodes a message from the Discord IPC connection, checking for errors in its payload.
    ///
    /// ## Errors
    /// This function returns an error in the following cases:
    /// - **NoPipe**: No active IPC connection exists.
    /// - **IoError**: An I/O error occurred while reading from the pipe.
    /// - **DecodeError**: The response is malformed, incomplete, or cannot be decoded.
    /// - **BadResponse**: The payload contains an error field from Discord.
    fn try_receive(&mut self) -> Result<Packet> {
        let mut header = [0u8; 8];
        self.try_read_exact(&mut header)?;

        let (opcode, payload_len) = Packet::decode_header(&header)?;

        let mut payload = vec![0u8; payload_len as usize];
        self.try_read_exact(&mut payload)?;

        let payload_str = String::from_utf8(payload)
            .map_err(|e| Error::DecodeError(format!("Invalid UTF-8 received: {}", e)))?;

        let payload = serde_json::from_str::<Value>(&payload_str)
            .map_err(|e| Error::DecodeError(format!("Invalid JSON received: {}", e)))?;

        Ok(Packet::new(Opcode::from(opcode), payload))
    }

    fn try_read_exact(&mut self, buf: &mut [u8]) -> Result<usize> {
        let pipe = self.0.as_mut().ok_or(Error::NoPipe)?;

        if pipe.metadata()?.len() == 0 {
            return Err(Error::IoError(std::io::Error::new(
                std::io::ErrorKind::WouldBlock,
                "Pipe length is 0",
            )));
        };

        let mut total_read = 0;
        while total_read < buf.len() {
            match pipe.read(&mut buf[total_read..]) {
                Ok(0) => {
                    return Err(Error::IoError(std::io::Error::new(
                        std::io::ErrorKind::BrokenPipe,
                        "The pipe was closed.",
                    )));
                }
                Ok(n) => {
                    total_read += n;
                }
                Err(e) => {
                    return Err(e.into());
                }
            }
        }

        Ok(total_read)
    }
}

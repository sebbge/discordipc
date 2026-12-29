// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::{
    packet::{Opcode, Packet},
    Error, Result,
};
use serde_json::Value;
use std::io::{ErrorKind, Read, Write};

#[cfg(windows)]
use std::fs::{File, OpenOptions};
#[cfg(unix)]
use std::{net::Shutdown, os::unix::net::UnixStream};

#[cfg(windows)]
type Stream = File;
#[cfg(unix)]
type Stream = UnixStream;

#[derive(Default)]
pub struct Pipe {
    stream: Option<Stream>,
    buffer: Vec<u8>,
}

impl Pipe {
    const HEADER_SIZE: usize = 8;

    // IPC path depends on the installation method
    #[cfg(unix)]
    const SOCKET_DIRS: [&str; 9] = [
        "",
        "app/com.discordapp.Discord",
        "app/com.discordapp.DiscordCanary",
        "app/dev.vencord.Vesktop",
        ".flatpak/com.discordapp.Discord/xdg-run",
        ".flatpak/com.discordapp.DiscordCanary/xdg-run",
        ".flatpak/dev.vencord.Vesktop/xdg-run",
        "snap.discord",
        "snap.discord-canary",
    ];

    /// Attempts to open a Discord's IPC pipe.
    ///
    /// The implementation is different depending on the platform and the installation method
    ///
    /// ## Errors
    /// - **NoAvailablePipes**: No valid IPC pipe or socket was found.
    pub fn open(&mut self) -> Result<()> {
        self.buffer.clear();

        #[cfg(windows)]
        {
            self.stream = (0..10).find_map(|i| {
                let pipe = format!(r"\\.\pipe\discord-ipc-{}", i);
                OpenOptions::new().read(true).write(true).open(&pipe).ok()
            });
        }

        #[cfg(unix)]
        {
            let runtime_dir = std::env::var_os("XDG_RUNTIME_DIR")
                .or(std::env::var_os("TMPDIR"))
                .map(std::path::PathBuf::from)
                .unwrap_or(std::env::temp_dir());

            self.stream = (0..10).find_map(|i| {
                Self::SOCKET_DIRS.iter().find_map(|dir| {
                    let socket_path = runtime_dir.join(dir).join(format!("discord-ipc-{}", i));
                    UnixStream::connect(socket_path).ok().and_then(|stream| {
                        stream.set_nonblocking(true).ok()?;
                        Some(stream)
                    })
                })
            });
        }

        self.stream.as_ref().ok_or(Error::NoAvailablePipes)?;

        Ok(())
    }

    /// Closes the Discord IPC pipe.
    ///
    /// ## Errors
    /// - **NoPipe**: No active IPC pipe exists.
    /// - **IoError**: An I/O error occurred while flushing or shutting down the pipe.
    pub fn close(&mut self) -> Result<()> {
        let mut pipe = self.stream.take().ok_or(Error::NoPipe)?;

        pipe.flush()?;
        #[cfg(unix)]
        pipe.shutdown(Shutdown::Both)?;

        Ok(())
    }

    /// Sends a packet to the active IPC pipe.
    ///
    /// ## Errors
    /// - **NoPipe**: No active IPC pipe exists.
    /// - **IoError**: An I/O error occurred while writing to the pipe.
    pub fn send(&mut self, packet: Packet) -> Result<()> {
        let pipe = self.stream.as_mut().ok_or(Error::NoPipe)?;

        let payload = packet.payload.to_string();
        let payload_len = payload.len() as u32;

        let opcode = packet.opcode as u32;

        let mut frame = Vec::with_capacity(Self::HEADER_SIZE + payload.len());
        frame.extend_from_slice(&opcode.to_le_bytes());
        frame.extend_from_slice(&payload_len.to_le_bytes());
        frame.extend_from_slice(payload.as_bytes());

        pipe.write_all(&frame)?; // Discord expects whole frames
        pipe.flush()?;

        Ok(())
    }

    /// Receives and decodes a packet from the pipe.
    ///
    /// ## Errors
    /// - **NoPipe**: No active IPC pipe exists.
    /// - **IoError**: An I/O error occurred while reading from the pipe.
    ///     - **WouldBlock**: No data available to read at the moment.
    /// - **DecodeError**: The response is malformed, incomplete, or cannot be decoded.
    pub fn try_receive(&mut self) -> Result<Packet> {
        self.fill_buffer(Self::HEADER_SIZE)?;

        let mut header = [0u8; Self::HEADER_SIZE];
        header.copy_from_slice(&self.buffer[..Self::HEADER_SIZE]);
        let decoded = Packet::decode_header(&header);
        if decoded.is_err() {
            self.buffer.clear();
        }
        let (opcode, payload_len) = decoded?;

        let frame_size = Self::HEADER_SIZE + payload_len as usize;
        self.fill_buffer(frame_size)?;
        let payload = self.buffer[Self::HEADER_SIZE..frame_size].to_vec();
        self.buffer.clear();

        let payload_str = String::from_utf8(payload)
            .map_err(|e| Error::DecodeError(format!("Invalid UTF-8 received: {}", e)))?;

        let payload = serde_json::from_str::<Value>(&payload_str)
            .map_err(|e| Error::DecodeError(format!("Invalid JSON received: {}", e)))?;

        Ok(Packet::new(Opcode::try_from(opcode)?, payload))
    }

    fn fill_buffer(&mut self, size: usize) -> Result<()> {
        let pipe = self.stream.as_mut().ok_or(Error::NoPipe)?;

        while self.buffer.len() < size {
            #[cfg(windows)]
            let closed = pipe.write(&[]).err(); // fails if Discord closed the pipe

            #[cfg(windows)] // Avoids blocking while waiting for data on Windows.
            // On unix, the pipe is already opened in `non_blocking` mode.
            if pipe.metadata()?.len() == 0 {
                return Err(Error::IoError(
                    closed.unwrap_or(ErrorKind::WouldBlock.into()),
                ));
            }

            let filled = self.buffer.len();
            self.buffer.resize(size, 0);
            let read = pipe.read(&mut self.buffer[filled..]);
            self.buffer
                .truncate(filled + read.as_ref().map_or(0, |n| *n));

            match read {
                Ok(0) => return Err(Error::IoError(ErrorKind::UnexpectedEof.into())),
                Ok(_) => (),
                Err(e) if e.kind() == ErrorKind::Interrupted => (),
                Err(e) => return Err(Error::IoError(e)),
            }
        }

        Ok(())
    }
}

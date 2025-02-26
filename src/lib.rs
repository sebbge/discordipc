mod entities;
mod error;

// Public
pub use entities::activity;
pub use entities::packet;
pub use entities::pipe::{Pipe, Sender};
pub use error::Error;
pub type Result<T> = std::result::Result<T, Error>;

// Private
use entities::event_handler::{CallbackFn, EventHandler};
use packet::{Opcode, Packet};
// Private traits

use entities::pipe::Receiver;

// External
use serde_json::{json, Value};
#[cfg(windows)]
use std::fs::OpenOptions;
#[cfg(unix)]
use std::{env, net::Shutdown, path::PathBuf};
use std::{
    io::Write,
    sync::{Arc, Mutex},
    thread,
};

pub struct Client {
    client_id: String,
    pipe: Arc<Mutex<Pipe>>,
    handler: Arc<Mutex<EventHandler>>,
    thread: Option<thread::JoinHandle<()>>,
}
impl Client {
    pub fn new(client_id: impl Into<String>) -> Self {
        Self {
            client_id: client_id.into(),
            pipe: Arc::new(Mutex::new(Pipe(None))),
            handler: Arc::new(Mutex::new(EventHandler::default())),
            thread: None,
        }
    }

    /* Event register */
    pub fn on(&self, evt: impl Into<String>, callback: impl CallbackFn) {
        let mut handler = self.handler.lock().unwrap();
        handler.on(evt, callback);
    }

    pub fn once(&self, evt: impl Into<String>, callback: impl CallbackFn) {
        let mut handler = self.handler.lock().unwrap();
        handler.once(evt, callback);
    }

    pub fn on_nonce(&self, nonce: impl Into<String>, callback: impl CallbackFn) {
        let mut handler = self.handler.lock().unwrap();
        handler.on_nonce(nonce, callback);
    }

    pub fn once_nonce(&self, nonce: impl Into<String>, callback: impl CallbackFn) {
        let mut handler = self.handler.lock().unwrap();
        handler.once_nonce(nonce, callback);
    }
    //

    fn listen(&mut self) {
        let handler = Arc::clone(&self.handler);
        let reader = Arc::clone(&self.pipe);

        println!("[📡] Listening...");
        self.thread = Some(thread::spawn(move || loop {
            std::thread::sleep(std::time::Duration::from_millis(100));

            let mut reader = reader.lock().unwrap();

            match reader.try_receive() {
                Ok(packet) => {
                    let mut handler = handler.lock().unwrap();
                    handler.handle(&mut reader, packet);
                }
                Err(Error::NoPipe) => {
                    break;
                }
                Err(e) => {
                    if e.is_io_would_block() {
                        continue;
                    } else if e.is_io_broken_pipe() {
                        eprintln!("Connection lost: {}", e);
                        break;
                    }

                    eprintln!("{}", e);
                    break;
                }
            }
        }));
    }

    pub fn connect(&mut self) -> Result<()> {
        let mut pipe = self.pipe.lock().unwrap();

        #[cfg(windows)]
        {
            pipe.0 = (0..10).find_map(|i| {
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

            pipe.0 = (0..10).find_map(|i| {
                possible_dirs.iter().find_map(|dir| {
                    let socket_path = dir.join(format!("discord-ipc-{}", i));
                    UnixStream::connect(socket_path).ok()
                })
            });
        }

        pipe.0.as_ref().ok_or(Error::NoAvailablePipes)?;
        drop(pipe);

        self.listen();

        let handshake = json!({
            "v": 1,
            "client_id": self.client_id
        });
        self.send(Packet::new(Opcode::Handshake, handshake))?;

        Ok(())
    }

    pub fn disconnect(&mut self) -> Result<()> {
        let mut pipe = self.pipe.lock().unwrap().0.take().ok_or(Error::NoPipe)?;

        pipe.flush()?;
        #[cfg(unix)]
        pipe.shutdown(Shutdown::Both)?;
        drop(pipe);

        Ok(())
    }

    pub fn send(&mut self, packet: Packet) -> Result<()> {
        let mut pipe = self.pipe.lock().unwrap();
        pipe.send(packet)
    }
    /* ABSTRACTIONS */
    pub fn check_connection(&mut self) -> Result<()> {
        let packet = Packet::new(Opcode::Ping, Value::from("ping"));
        self.send(packet)?;

        Ok(())
    }
}

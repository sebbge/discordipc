use crate::{
    entities::{
        packet::{Opcode, Packet},
        pipe::Pipe,
    },
    event_handler::{CallbackFn, EventHandler},
    Error, Result,
};
use serde_json::{json, Value};
#[cfg(windows)]
use std::fs::OpenOptions;
#[cfg(unix)]
use std::os::unix::net::UnixStream;
use std::{
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};

pub struct InnerClient {
    client_id: String,
    pipe: Mutex<Pipe>,
    handler: EventHandler,
    thread: Mutex<Option<thread::JoinHandle<()>>>,
}
impl InnerClient {
    pub fn new(client_id: impl Into<String>) -> Self {
        Self {
            client_id: client_id.into(),
            pipe: Mutex::new(Pipe(None)),
            handler: EventHandler::default(),
            thread: Mutex::new(None),
        }
    }

    /* Event register */
    pub fn on(&self, evt_or_nonce: impl Into<String>, callback: impl CallbackFn) {
        self.handler.on(evt_or_nonce, callback);
    }

    pub fn once(&self, evt_or_nonce: impl Into<String>, callback: impl CallbackFn) {
        self.handler.once(evt_or_nonce, callback);
    }

    //

    fn listen(&self, shared: Arc<InnerClient>) {
        let mut thread = self.thread.lock().unwrap();
        let client = Arc::clone(&shared);

        #[cfg(debug_assertions)]
        println!("[📡] Listening...");

        *thread = Some(thread::spawn(move || loop {
            thread::sleep(Duration::from_millis(100));

            let mut pipe = client.pipe.lock().unwrap();
            match pipe.try_receive() {
                Ok(packet) => {
                    drop(pipe);
                    client.handler.handle(&Arc::clone(&shared), packet);
                }
                Err(Error::NoPipe) => {
                    break;
                }
                Err(e) => {
                    if e.is_io_would_block() {
                        continue;
                    }

                    #[cfg(debug_assertions)]
                    eprintln!("Error in listener thread: {}", e);

                    break;
                }
            }
        }));
    }

    pub fn connect(&self, shared: Arc<InnerClient>) -> Result<()> {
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
            let runtime_dir = std::env::var_os("XDG_RUNTIME_DIR")
                .or(std::env::var_os("TMPDIR"))
                .map(std::path::PathBuf::from)
                .unwrap_or(std::env::temp_dir());

            // IPC path depends on the installation method
            let possible_dirs = [
                runtime_dir.clone(),
                runtime_dir.join("app").join("com.discordapp.Discord"),
                runtime_dir.join("snap.discord"),
            ];

            pipe.0 = (0..10).find_map(|i| {
                possible_dirs.iter().find_map(|dir| {
                    let socket_path = dir.join(format!("discord-ipc-{}", i));
                    UnixStream::connect(socket_path).ok().and_then(|stream| {
                        stream.set_nonblocking(true).ok()?;
                        Some(stream)
                    })
                })
            });
        }

        pipe.0.as_ref().ok_or(Error::NoAvailablePipes)?;
        drop(pipe);

        self.listen(shared);

        let handshake = json!({
            "v": 1,
            "client_id": self.client_id
        });
        self.send(Packet::new(Opcode::Handshake, handshake))?;

        Ok(())
    }

    pub fn disconnect(&self) -> Result<()> {
        let mut pipe = self.pipe.lock().unwrap();
        pipe.close()
    }

    pub fn send(&self, packet: Packet) -> Result<()> {
        let mut pipe = self.pipe.lock().unwrap();
        pipe.send(packet)
    }

    /* ABSTRACTIONS */
    pub fn check_connection(&self) -> Result<()> {
        let packet = Packet::new(Opcode::Ping, Value::from("ping"));
        self.send(packet)
    }
}

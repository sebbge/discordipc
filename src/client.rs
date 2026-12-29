// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::{
    entities::{
        packet::{Opcode, Packet},
        pipe::Pipe,
    },
    Error, Result,
};
use serde_json::json;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock, Weak};
use std::{io::ErrorKind, thread, time::Duration};
use threadpool::ThreadPool;

pub struct InnerClient {
    client_id: String,
    pipe: Mutex<Pipe>,
    listener: OnceLock<Weak<InnerClient>>,
    callbacks: Mutex<HashMap<String, Callback>>,
    workers: Mutex<ThreadPool>,
}
impl InnerClient {
    const LISTEN_INTERVAL: Duration = Duration::from_millis(100);
    const REPLY_INTERVAL: Duration = Duration::from_millis(10);

    pub fn new(client_id: impl Into<String>) -> Self {
        Self {
            client_id: client_id.into(),
            pipe: Mutex::new(Pipe::default()),
            listener: OnceLock::new(),
            callbacks: Mutex::new(HashMap::new()),
            workers: Mutex::new(ThreadPool::new(1)),
        }
    }

    /// Sets the number of worker threads processing Discord IPC callbacks (default to 1).
    ///
    /// ## Note
    /// - This function has no effect if `num_threads` is `0` or greater than `10`.
    pub fn set_workers(&self, num_threads: usize) {
        if num_threads != 0 && num_threads <= 10 {
            let mut workers = self.workers.lock().unwrap();
            workers.set_num_threads(num_threads);
        }
    }

    /// Listens for incoming packets from the Discord IPC connection and handles them.
    /// This function spawns a thread that continuously checks for incoming data.
    fn listen(&self, client: Arc<InnerClient>) {
        self.listener.get_or_init(|| Arc::downgrade(&client));

        thread::spawn(move || loop {
            let mut pipe = client.pipe.lock().unwrap();
            match pipe.try_receive() {
                Ok(incoming_packet) => {
                    client.handle(incoming_packet, Arc::clone(&client));
                    continue;
                }
                Err(Error::NoPipe) => break,
                Err(Error::IoError(e)) => match e.kind() {
                    ErrorKind::BrokenPipe
                    | ErrorKind::UnexpectedEof
                    | ErrorKind::ConnectionReset => break,
                    _ => (),
                },
                Err(_) => (),
            }

            drop(pipe);
            thread::sleep(Self::LISTEN_INTERVAL);
        });
    }

    pub fn connect(&self, client: Arc<InnerClient>) -> Result<()> {
        self.pipe.lock().unwrap().open()?;
        self.listen(client);
        let handshake = json!({"v": 1, "client_id": self.client_id});
        self.send(Packet::new(Opcode::Handshake, handshake))
    }

    pub fn connect_and_wait(&self, client: Option<Arc<InnerClient>>) -> Result<Packet> {
        self.pipe.lock().unwrap().open()?;
        if let Some(client) = client {
            self.listen(client);
        };
        let handshake = json!({"v": 1, "client_id": self.client_id});
        self.send_and_wait(Packet::new(Opcode::Handshake, handshake))
    }

    /// Sends a packet to the active IPC pipe.
    ///
    /// ## Errors
    /// This function can return an error in the following cases:
    /// - **NoPipe**: No active IPC connection exists.
    /// - **IoError**: An I/O error occurred while writing into the IPC pipe.
    pub fn send(&self, packet: Packet) -> Result<()> {
        self.pipe.lock().unwrap().send(packet)
    }

    /// Sends a packet to the active IPC pipe and waits for its response.
    ///
    /// ## Errors
    /// This function can return an error in the following cases:
    /// - **NoPipe**: No active IPC connection exists.
    /// - **IoError**: An I/O error occurred while writing to the IPC pipe.
    /// - **DecodeError**: The response is malformed, incomplete, or cannot be decoded.
    pub fn send_and_wait(&self, packet: Packet) -> Result<Packet> {
        let nonce = packet.nonce().cloned();
        let mut pipe = self.pipe.lock().unwrap();
        pipe.send(packet)?;

        loop {
            match pipe.try_receive() {
                Ok(packet) if packet.is_reply_to(nonce.as_ref()) => return Ok(packet),
                Ok(packet) => {
                    if let Some(client) = self.listener.get().and_then(Weak::upgrade) {
                        self.handle(packet, client);
                    }
                }
                Err(Error::IoError(e)) if e.kind() == ErrorKind::WouldBlock => {
                    thread::sleep(Self::REPLY_INTERVAL)
                }
                Err(e) => return Err(e),
            };
        }
    }

    /// Closes the Discord IPC connection.
    ///
    /// ## Errors
    /// This function returns an error in the following cases:
    /// - **NoPipe**: No active IPC connection exists.
    /// - **IoError**: An I/O error occurred while flushing or shutting down the connection.
    pub fn disconnect(&self) -> Result<()> {
        self.pipe.lock().unwrap().close()
    }
}

// === Event handler ===
pub trait CallbackFn: Fn(Arc<InnerClient>, Packet) + Send + 'static + Sync {}
impl<T: Fn(Arc<InnerClient>, Packet) + Send + 'static + Sync> CallbackFn for T {}

enum Callback {
    On(Arc<dyn CallbackFn>),
    Once(Box<dyn CallbackFn>),
}

impl InnerClient {
    /// Registers a callback that will be invoked whenever the specified id is triggered.
    /// The callback will be called every time the event occurs.
    ///
    /// ## Parameters
    /// - `id`: A unique identifier for the event, such as:
    ///   - A predefined event like `"READY"`.
    ///   - A nonce.
    ///   - An [Opcode](crate::entities::packet::Opcode).
    /// - `callback`: A function or closure that will be executed when the event is triggered. The callback
    ///   must take two parameters:
    ///   - `client`: A reference to the [`Client`]
    ///   - `packet`: The received [`Packet`]
    ///
    /// ## Note
    /// If the callback `id` was already registered, it will overwrite the existing one.
    ///
    /// ## Example
    /// ```rust,no_run
    /// use discordipc::{Client, packet::{Opcode, Packet}};
    ///
    /// fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let client = Client::new("<application_id>");
    ///
    ///     client.on("READY", |client, packet| {
    ///         println!("Connected");    
    ///         client.send(Packet::new(Opcode::Ping, "")); // Send a ping
    ///     });
    ///
    ///     client.on(Opcode::Pong, |_, _| {
    ///         println!("Pong!");    
    ///     });
    ///
    ///     client.connect()?;
    ///
    ///     Ok(())
    /// }
    /// ```
    pub fn on(&self, id: impl Into<String>, callback: impl CallbackFn) {
        let callback = Callback::On(Arc::new(callback));
        self.callbacks.lock().unwrap().insert(id.into(), callback);
    }

    /// Registers a one-time callback that will be invoked only once when the specified id is triggered.
    /// After the callback is invoked, it will be removed from the list.
    ///
    /// ## Parameters
    /// - `id`: A unique identifier for the event, such as:
    ///   - A predefined event like `"READY"`.
    ///   - A nonce.
    ///   - An [Opcode](crate::entities::packet::Opcode).
    /// - `callback`: A function or closure that will be executed when the event is triggered. The callback
    ///   must take two parameters:
    ///   - `client`: A reference to the [`Client`]
    ///   - `packet`: The received [`Packet`]
    ///
    /// ## Note
    /// If the callback `id` was already registered, it will overwrite the existing one.
    ///
    /// ## Example
    /// ```rust,no_run
    /// use discordipc::{Client, packet::{Opcode, Packet}, activity::Activity};
    ///
    /// fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let client = Client::new("<application_id>");
    ///
    ///     client.on("READY", move |client, _| {
    ///         let initial_activity = Activity::new().details("test");
    ///         let nonce = Packet::generate_nonce();
    ///         let packet = Packet::new_activity(Some(&initial_activity), Some(&nonce));
    ///
    ///         client.once(nonce, |_, response| {
    ///             // This callback will be triggered only once
    ///             println!("Activity set");
    ///         });
    ///     });
    ///
    ///     client.connect()?;
    ///
    ///     Ok(())
    /// }
    /// ```
    pub fn once(&self, id: impl Into<String>, callback: impl CallbackFn) {
        let callback = Callback::Once(Box::new(callback));
        self.callbacks.lock().unwrap().insert(id.into(), callback);
    }

    /// Processes an incoming packet by extracting its opcode, event, and `nonce`,
    /// then invoking the corresponding callback.
    fn handle(&self, packet: Packet, client: Arc<InnerClient>) {
        let mut handled = false;

        if let Some(event) = packet.payload.get("evt").and_then(|v| v.as_str()) {
            handled |= self.trigger(event, Arc::clone(&client), packet.clone());
        }
        if let Some(nonce) = packet.nonce().and_then(|v| v.as_str()) {
            handled |= self.trigger(nonce, Arc::clone(&client), packet.clone());
        }

        let opcode = packet.opcode.to_string();
        handled |= self.trigger(&opcode, Arc::clone(&client), packet.clone());

        if !handled {
            self.trigger("_unhandled", client, packet);
        }
    }

    /// Triggers the callback associated with the provided callback id, executing it in a worker thread.
    ///  
    /// If the callback is [`Callback::Once`], it runs once and is then removed.
    ///  
    /// If the callback is [`Callback::On`], it remains registered for future packets.
    ///
    /// Returns `true` if a callback was registered for `callback_id`.
    fn trigger(&self, callback_id: &str, client: Arc<InnerClient>, packet: Packet) -> bool {
        let Some(callback) = self.callbacks.lock().unwrap().remove(callback_id) else {
            return false;
        };

        let workers = self.workers.lock().unwrap();
        match callback {
            Callback::Once(cb) => workers.execute(move || cb(client, packet)),
            Callback::On(cb) => {
                let cb_on = Arc::clone(&cb);
                workers.execute(move || cb_on(client, packet));

                let mut callbacks = self.callbacks.lock().unwrap();
                callbacks.insert(callback_id.to_string(), Callback::On(cb));
            }
        }

        true
    }
}

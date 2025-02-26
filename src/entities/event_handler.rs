use crate::entities::{packet::Packet, pipe::Pipe};

use std::collections::HashMap;

pub trait CallbackFn: Fn(&mut Pipe, Packet) + Send + 'static {}
impl<T: Fn(&mut Pipe, Packet) + Send + 'static> CallbackFn for T {}

enum Callback {
    Once(Box<dyn CallbackFn>),
    On(Box<dyn CallbackFn>),
}

#[derive(Default)]
pub struct EventHandler {
    event: HashMap<String, Callback>,
    nonce: HashMap<String, Callback>,
}
impl EventHandler {
    pub fn on(&mut self, evt: impl Into<String>, callback: impl CallbackFn) {
        let callback = Callback::On(Box::new(callback));
        self.event.insert(evt.into(), callback);
    }

    pub fn once(&mut self, evt: impl Into<String>, callback: impl CallbackFn) {
        let callback = Callback::Once(Box::new(callback));
        self.event.insert(evt.into(), callback);
    }

    pub fn on_nonce(&mut self, nonce: impl Into<String>, callback: impl CallbackFn) {
        let callback = Callback::On(Box::new(callback));
        self.nonce.insert(nonce.into(), callback);
    }

    pub fn once_nonce(&mut self, nonce: impl Into<String>, callback: impl CallbackFn) {
        let callback = Callback::Once(Box::new(callback));
        self.nonce.insert(nonce.into(), callback);
    }
}

impl EventHandler {
    pub fn handle(&mut self, pipe: &mut Pipe, packet: Packet) {
        let mut triggered = false;
        println!("A packet has been received. ({})", &packet.opcode);

        if let Some(evt) = packet.payload.get("evt").and_then(|v| v.as_str()) {
            println!("[🚨] Received event: {evt}");
            self.trigger(evt, pipe, packet.clone());
            triggered = true;
        }

        if let Some(nonce) = packet.payload.get("nonce").and_then(|v| v.as_str()) {
            println!("[🚨] Received nonce: {nonce}");
            self.trigger(nonce, pipe, packet.clone());
            triggered = true;
        }

        if !triggered {
            println!("[unknown packet] {:#?}", &packet);
        }
    }

    fn trigger(&mut self, id: &str, pipe: &mut Pipe, packet: Packet) {
        if let Some(callback) = self.event.remove(id) {
            println!("[triggered:{}] {:#?}", &id, &packet);
            match callback {
                Callback::Once(callback) => callback(pipe, packet),
                Callback::On(callback) => {
                    callback(pipe, packet);
                    self.event.insert(id.to_string(), Callback::On(callback));
                }
            }
        } else {
            println!("[unhandled] {:#?}", &packet);
        }
    }
}

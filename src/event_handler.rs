use crate::{client::InnerClient, entities::packet::Packet};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

pub trait CallbackFn: Fn(&Arc<InnerClient>, Packet) + Send + 'static {}
impl<T: Fn(&Arc<InnerClient>, Packet) + Send + 'static> CallbackFn for T {}

enum Callback {
    Once(Box<dyn CallbackFn>),
    On(Box<dyn CallbackFn>),
}

#[derive(Default)]
pub struct EventHandler {
    callbacks: Mutex<HashMap<String, Callback>>,
}
impl EventHandler {
    pub fn on(&self, evt_or_nonce: impl Into<String>, callback: impl CallbackFn) {
        let mut callbacks = self.callbacks.lock().unwrap();
        let callback = Callback::On(Box::new(callback));
        callbacks.insert(evt_or_nonce.into(), callback);
    }

    pub fn once(&self, evt_or_nonce: impl Into<String>, callback: impl CallbackFn) {
        let mut callbacks = self.callbacks.lock().unwrap();
        let callback = Callback::Once(Box::new(callback));
        callbacks.insert(evt_or_nonce.into(), callback);
    }

    pub fn handle(&self, client: &Arc<InnerClient>, packet: Packet) {
        let mut triggered = false;
        println!("A packet has been received. ({:#?})", &packet.opcode);

        if let Some(evt) = packet.payload.get("evt").and_then(|v| v.as_str()) {
            println!("[🚨] Triggered event: {evt}");
            self.trigger(evt, client, packet.clone());
            triggered = true;
        }

        if let Some(nonce) = packet.payload.get("nonce").and_then(|v| v.as_str()) {
            println!("[🚨] Triggered nonce: {nonce}");
            self.trigger(nonce, client, packet.clone());
            triggered = true;
        }

        if !triggered {
            #[cfg(debug_assertions)]
            println!("[unknown packet] {:#?}", &packet);
        }
    }

    fn trigger(&self, callback_id: &str, client: &Arc<InnerClient>, packet: Packet) {
        let mut callbacks = self.callbacks.lock().unwrap();
        let callback = callbacks.remove(callback_id);
        drop(callbacks);

        if let Some(callback) = callback {
            match callback {
                Callback::Once(callback) => callback(client, packet),
                Callback::On(callback) => {
                    callback(client, packet);
                    let mut callbacks = self.callbacks.lock().unwrap();
                    callbacks.insert(callback_id.to_string(), Callback::On(callback));
                }
            };
        } else if cfg!(debug_assertions) {
            println!("[unhandled] {:#?}", &packet);
        }
    }
}

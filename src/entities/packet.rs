use crate::{activity::Activity, Error, Result};
use serde_json::{json, Value};

const MAX_PAYLOAD_SIZE: u32 = 2048; //2KB

pub enum Incoming {
    Success(Packet),
    Failure(Packet, String),
}

#[derive(Debug, Clone)]
pub struct Packet {
    pub opcode: Opcode,
    pub payload: Value,
}
impl Packet {
    pub fn new(opcode: Opcode, payload: impl Into<Value>) -> Self {
        Self {
            opcode,
            payload: payload.into(),
        }
    }

    pub fn generate_nonce() -> String {
        uuid::Uuid::new_v4().to_string()
    }

    pub fn new_activity(activity: Option<&Activity>, nonce: Option<&str>) -> Self {
        let activity = json!({
            "cmd": "SET_ACTIVITY",
            "args": {
                "pid": std::process::id(),
                "activity": activity
            },
            "nonce": nonce.map(|v| v.to_string()).unwrap_or_else(Self::generate_nonce)
        });

        Self::new(Opcode::Frame, activity)
    }

    /// Decodes a Discord IPC response header.
    ///
    /// ## Errors
    /// - **DecodeError**: If the header is malformed, incomplete, or cannot be decoded.
    pub fn decode_header(header: &[u8; 8]) -> Result<(u32, u32)> {
        let opcode = u32::from_le_bytes(
            header[0..4]
                .try_into()
                .map_err(|_| Error::DecodeError("Invalid header length".to_string()))?,
        );

        let payload_len = u32::from_le_bytes(
            header[4..8]
                .try_into()
                .map_err(|_| Error::DecodeError("Invalid payload length".to_string()))?,
        );

        if payload_len > MAX_PAYLOAD_SIZE {
            return Err(Error::DecodeError(format!(
                "Payload exceeds {} bytes: {}",
                MAX_PAYLOAD_SIZE, payload_len
            )));
        }

        Ok((opcode, payload_len))
    }

    /// Checks for errors in a Discord IPC response payload.
    pub fn filter(self) -> Incoming {
        let get_err_message = |v: &Value| -> Option<String> {
            let code = v.get("code")?;
            let message = v.get("message")?;
            Some(format!("({}) {}", code, message))
        };

        if self.payload.get("evt") == Some(&Value::from("ERROR")) {
            if let Some(data) = self.payload.get("data") {
                if let Some(error_message) = get_err_message(data) {
                    return Incoming::Failure(self, error_message);
                }
            }
        }

        if let Some(error_message) = get_err_message(&self.payload) {
            return Incoming::Failure(self, error_message);
        }

        Incoming::Success(self)
    }
}

#[derive(Debug, Clone)]
pub enum Opcode {
    Handshake,
    Frame,
    Close,
    Ping,
    Pong,
    Unknown(u32),
}
impl From<Opcode> for u32 {
    fn from(opcode: Opcode) -> u32 {
        match opcode {
            Opcode::Handshake => 0,
            Opcode::Frame => 1,
            Opcode::Close => 2,
            Opcode::Ping => 3,
            Opcode::Pong => 4,
            Opcode::Unknown(n) => n,
        }
    }
}
impl From<u32> for Opcode {
    fn from(n: u32) -> Opcode {
        match n {
            0 => Opcode::Handshake,
            1 => Opcode::Frame,
            2 => Opcode::Close,
            3 => Opcode::Ping,
            4 => Opcode::Pong,
            other => Opcode::Unknown(other),
        }
    }
}
impl std::fmt::Display for Opcode {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Opcode::Handshake => write!(f, "Handshake"),
            Opcode::Frame => write!(f, "Frame"),
            Opcode::Close => write!(f, "Close"),
            Opcode::Ping => write!(f, "Ping"),
            Opcode::Pong => write!(f, "Pong"),
            Opcode::Unknown(n) => write!(f, "Unknown({})", n),
        }
    }
}
impl From<Opcode> for String {
    fn from(opcode: Opcode) -> Self {
        opcode.to_string()
    }
}

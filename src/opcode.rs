#[derive(Debug)]
#[repr(u32)]
pub enum Opcode {
    Handhsake,
    Frame,
    Close,
    Ping,
    Pong,
}
impl From<Opcode> for u32 {
    fn from(opcode: Opcode) -> u32 {
        opcode as u32
    }
}

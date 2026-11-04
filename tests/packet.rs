use discordipc::{
    activity::Party,
    packet::{Opcode, Packet},
};
use serde_json::json;

#[test]
fn decode_header_reads_little_endian() {
    let header = [1, 0, 0, 0, 42, 0, 0, 0]; // opcode 1, payload of 42 bytes
    assert_eq!(Packet::decode_header(&header).unwrap(), (1, 42));
}

#[test]
fn decode_header_rejects_oversized_payload() {
    let header = [1, 0, 0, 0, 0, 0, 0x10, 0]; // payload of 1 MB
    assert!(Packet::decode_header(&header).is_err());
}

#[test]
fn unknown_opcode_is_an_error() {
    assert!(Opcode::try_from(9).is_err());
}

#[test]
fn filter_detects_error_responses() {
    let error = json!({"evt": "ERROR", "data": {"code": 4000, "message": "Invalid"}});
    assert!(Packet::new(Opcode::Frame, error).filter().is_err());

    let ready = json!({"evt": "READY", "data": {}});
    assert!(Packet::new(Opcode::Frame, ready).filter().is_ok());
}

#[test]
fn party_size_can_be_set_in_steps() {
    let party = Party::new().current_size(2).max_size(4);
    assert_eq!(party.size, Some([2, 4]));
}

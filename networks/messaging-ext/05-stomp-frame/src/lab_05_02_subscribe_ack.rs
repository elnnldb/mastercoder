//! Lab 05-02 — STOMP SUBSCRIBE / ACK frames
//!
//! **WHY:** Clients subscribe with id + ack mode; ACK confirms message-id.
//! **WORKED EXAMPLE:** Validate required headers on SUBSCRIBE/ACK.
//! **HARD MODE:** Wipe; rebuild.

use crate::lab_05_01_connect_send::{header, parse_frame, StompFrame};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AckMode {
    Auto,
    Client,
    ClientIndividual,
}

pub fn subscribe_id(frame: &StompFrame) -> Option<&str> {
    if frame.command != "SUBSCRIBE" {
        return None;
    }
    header(frame, "id")
}

pub fn subscribe_destination(frame: &StompFrame) -> Option<&str> {
    if frame.command != "SUBSCRIBE" {
        return None;
    }
    header(frame, "destination")
}

pub fn ack_mode(frame: &StompFrame) -> Option<AckMode> {
    match header(frame, "ack").unwrap_or("auto") {
        "auto" => Some(AckMode::Auto),
        "client" => Some(AckMode::Client),
        "client-individual" => Some(AckMode::ClientIndividual),
        _ => None,
    }
}

pub fn ack_message_id(frame: &StompFrame) -> Option<&str> {
    if frame.command != "ACK" {
        return None;
    }
    header(frame, "id").or_else(|| header(frame, "message-id"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_subscribe() {
        let raw = b"SUBSCRIBE\nid:sub-1\ndestination:/topic/t\nack:client\n\n\0";
        let f = parse_frame(raw).unwrap();
        assert_eq!(subscribe_id(&f), Some("sub-1"));
        assert_eq!(subscribe_destination(&f), Some("/topic/t"));
        assert_eq!(ack_mode(&f), Some(AckMode::Client));
    }

    #[test]
    fn parses_ack() {
        let raw = b"ACK\nid:msg-9\n\n\0";
        let f = parse_frame(raw).unwrap();
        assert_eq!(ack_message_id(&f), Some("msg-9"));
    }
}

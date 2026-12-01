//! Lab 04-02 — T=0 host state machine sketch
//! Failure modes: unexpected-pb · incomplete-sw · data-underrun

use crate::lab_04_01_procedure_byte::{Procedure, classify_pb};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum T0State {
    WaitPb,
    Sending { remaining: usize },
    WaitSw2 { sw1: u8 },
    Done { sw1: u8, sw2: u8 },
}

#[derive(Debug, Clone)]
pub struct T0Session {
    pub ins: u8,
    pub state: T0State,
    pub nulls: u32,
}

impl T0Session {
    pub fn new(ins: u8) -> Self {
        Self {
            ins,
            state: T0State::WaitPb,
            nulls: 0,
        }
    }

    pub fn on_byte(&mut self, b: u8, data_left: usize) -> Result<(), &'static str> {
        match self.state {
            T0State::WaitPb | T0State::Sending { .. } => {
                match classify_pb(self.ins, b)? {
                    Procedure::Null => {
                        self.nulls = self.nulls.saturating_add(1);
                        Ok(())
                    }
                    Procedure::AckAll => {
                        if data_left == 0 {
                            return Err("data-underrun");
                        }
                        self.state = T0State::Sending {
                            remaining: data_left,
                        };
                        Ok(())
                    }
                    Procedure::AckOne => {
                        if data_left == 0 {
                            return Err("data-underrun");
                        }
                        self.state = T0State::Sending { remaining: 1 };
                        Ok(())
                    }
                    Procedure::StatusHigh(sw1) => {
                        self.state = T0State::WaitSw2 { sw1 };
                        Ok(())
                    }
                }
            }
            T0State::WaitSw2 { sw1 } => {
                self.state = T0State::Done { sw1, sw2: b };
                Ok(())
            }
            T0State::Done { .. } => Err("unexpected-pb"),
        }
    }

    pub fn finish(&self) -> Result<(u8, u8), &'static str> {
        match self.state {
            T0State::Done { sw1, sw2 } => Ok((sw1, sw2)),
            T0State::WaitSw2 { .. } => Err("incomplete-sw"),
            _ => Err("incomplete-sw"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ack_then_sw() {
        let mut s = T0Session::new(0xA4);
        s.on_byte(0xA4, 5).unwrap();
        assert!(matches!(s.state, T0State::Sending { remaining: 5 }));
        s.on_byte(0x90, 0).unwrap();
        s.on_byte(0x00, 0).unwrap();
        assert_eq!(s.finish().unwrap(), (0x90, 0x00));
    }

    #[test]
    fn null_then_sw() {
        let mut s = T0Session::new(0xB0);
        s.on_byte(0x60, 0).unwrap();
        s.on_byte(0x60, 0).unwrap();
        assert_eq!(s.nulls, 2);
        s.on_byte(0x69, 0).unwrap();
        assert_eq!(s.finish(), Err("incomplete-sw"));
        s.on_byte(0x82, 0).unwrap();
        assert_eq!(s.finish().unwrap(), (0x69, 0x82));
    }

    #[test]
    fn underrun() {
        let mut s = T0Session::new(0xA4);
        assert_eq!(s.on_byte(0xA4, 0), Err("data-underrun"));
    }
}

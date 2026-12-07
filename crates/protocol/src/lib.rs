#![no_std]

extern crate serde;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub enum ClientMessage {
    Connected {  led_count: u32 },
    CommandResponse {
        id: u32,
        success: bool
    }
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub enum ServerMessage {
    Execute {
        id: u32,
        command: Command
    }
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub enum Command {
    SetLed { id: u8, r: u8, g: u8, b: u8 },
    Update,
    TurnOn,
    TurnOff,
}

use hidapi::{HidApi, HidDevice};
use std::{error::Error};

#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
pub enum StripDirection {
    LeftToRight,
    RightToLeft,
}

const VID: u16 = 0x20A0;
const PID: u16 = 0x41E5;

pub const LED_COUNT: usize = 32;
pub const LED_LEFT: usize = 8;
pub const LED_TOP: usize = 16;
pub const LED_RIGHT: usize = 8;
pub const STRIP_DIRECTION: StripDirection = StripDirection::LeftToRight;
// const REPORT_ID: u8 = 0x08;
const CHANNEL: u8 = 8;

// pub const FPS_DELAY: u64 = 20;

pub struct Controller {
    device: HidDevice,
}

impl Controller {
    pub fn new() -> Result<Self, Box<dyn Error>> {
        let api = HidApi::new()?;
        let device = api.open(VID, PID)?;

        println!("Blinkstick connected");

        Ok(Self { device })
    }

    pub fn set_all(&self, colors: &[[u8; 3]; LED_COUNT]) -> Result<(), hidapi::HidError> {
        let mut report = Vec::with_capacity(2 + LED_COUNT * 3);

        report.push(0x08);
        report.push(CHANNEL);

        for color in colors {
            report.push(color[1]);
            report.push(color[0]);
            report.push(color[2]);
        }
        
        self.device.send_feature_report(&report)?;
        
        Ok(())
    }
}
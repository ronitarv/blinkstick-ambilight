use crate::capture::frame::Frame;
use crate::blinkstick::controller::{
    StripDirection,
    LED_COUNT,
    LED_LEFT,
    LED_TOP,
    LED_RIGHT,
    STRIP_DIRECTION,
};

fn average_segment(
    frame: &Frame, x_start: usize, 
    x_end: usize, y_start: usize, y_end: usize) 
    -> [u8; 3] {

    const SAMPLE_STEP: usize = 2;

    let mut red: u64 = 0;
    let mut green: u64 = 0;
    let mut blue: u64 = 0;
    let mut count: u64 = 0;
    
    for y in (y_start..y_end).step_by(SAMPLE_STEP) {
        for x in (x_start..x_end).step_by(SAMPLE_STEP) {
            
            let pixel = frame.get_pixel(x, y);

            red += (pixel[0] as u64).pow(4);
            green += (pixel[1] as u64).pow(4);
            blue += (pixel[2] as u64).pow(4);

            count += 1;
        }
    }

    [
        ((red / count) as f64).powf(0.25) as u8,
        ((green / count) as f64).powf(0.25) as u8,
        ((blue / count) as f64).powf(0.25) as u8,
    ]
}

pub fn process_frame(frame: &Frame) -> [[u8; 3]; LED_COUNT] {
    let mut colors = [[0u8; 3]; LED_COUNT];
    let sample_height = 400.min(frame.height);
    let sample_width = 400.min(frame.width);

    // Left leds
    for led in 0..LED_LEFT {
        let y_start = frame.height - ((led + 1) * frame.height / LED_LEFT);
        let y_end = frame.height - (led * frame.height / LED_LEFT);
        let x_start = 0;

        colors[led] = average_segment(
            frame, x_start, sample_width, y_start, y_end);
    }

    // Top leds
    for led in 0..LED_TOP {
        let x_start = led * frame.width / LED_TOP;
        let x_end = (led + 1) * frame.width / LED_TOP;

        let y_start = 0;

        colors[LED_LEFT + led] = average_segment(
            frame, x_start, x_end, y_start, sample_height);
    }

    // Right leds
    for led in 0..LED_RIGHT {
        let y_start = led * frame.height / LED_RIGHT;
        let y_end = (led + 1) * frame.height / LED_RIGHT;
        let x_start = frame.width - sample_width;

        colors[LED_LEFT + LED_TOP + led] = average_segment(
            frame, x_start, frame.width, y_start, y_end);
    }

    match STRIP_DIRECTION {
        StripDirection::LeftToRight => {}
        StripDirection::RightToLeft => {
            colors.reverse();
        }
    }

    colors
}
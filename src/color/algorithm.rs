use crate::capture::frame::Frame;
use crate::blinkstick::controller::{
    StripDirection,
    LED_COUNT,
    LED_LEFT,
    LED_TOP,
    LED_RIGHT,
    STRIP_DIRECTION,
};

const RED_GAIN: f64 = 1.0;
const GREEN_GAIN: f64 = 0.75;
const BLUE_GAIN: f64 = 0.5;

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

            red += pixel[0] as u64;
            green += pixel[1] as u64;
            blue += pixel[2] as u64;

            count += 1;
        }
    }

    let r = (red / count) as f64 * RED_GAIN;
    let g = (green / count) as f64 * GREEN_GAIN;
    let b = (blue / count) as f64 * BLUE_GAIN;

    let max_channel = r.max(g).max(b);
    let min_channel = r.min(g).min(b);

    let saturation = if max_channel > 0.0 {
        (max_channel - min_channel) / max_channel
    } else {
        0.0
    };

    let brightness = 0.2126 * r + 0.7152 * g + 0.0722 * b;

    let normalized = (brightness / 255.0).clamp(0.0, 1.0);
    let gray_factor = (1.0 - saturation / 0.5).clamp(0.0, 1.0);
    
    let gray_darkening = (normalized / 0.5).powf(4.0);
    
    let factor = if normalized < 0.5 {
        1.0 - gray_factor * (1.0 - gray_darkening)
    } else {
        (normalized / 0.5).powf(4.0)
    };

    [
        (r * factor).round().clamp(0.0, 255.0) as u8,
        (g * factor).round().clamp(0.0, 255.0) as u8,
        (b * factor).round().clamp(0.0, 255.0) as u8,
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
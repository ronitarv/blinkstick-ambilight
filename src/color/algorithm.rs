use crate::capture::frame::Frame;
use crate::blinkstick::controller::{
    StripDirection,
    LED_COUNT,
    LED_LEFT,
    LED_TOP,
    LED_RIGHT,
    STRIP_DIRECTION,
};

enum Edge {
    Left,
    Top,
    Right,
}

const RED_GAIN: f64 = 1.0;
const GREEN_GAIN: f64 = 0.75;
const BLUE_GAIN: f64 = 0.5;

fn average_segment(
    frame: &Frame, edge: Edge, sample_depth: usize, x_start: usize, 
    x_end: usize, y_start: usize, y_end: usize) 
    -> [u8; 3] {

    const SAMPLE_STEP: usize = 2;

    let mut red: f64 = 0.0;
    let mut green: f64 = 0.0;
    let mut blue: f64 = 0.0;
    let mut total_weight: f64 = 0.0;
    
    for y in (y_start..y_end).step_by(SAMPLE_STEP) {
        for x in (x_start..x_end).step_by(SAMPLE_STEP) {
            
            let pixel = frame.get_pixel(x, y);

            let distance = match edge {
                Edge::Left => x - x_start,
                Edge::Top => y - y_start,
                Edge::Right => x_end - 1 - x
            };

            let norm_distance = (distance as f64 / sample_depth as f64).clamp(0.0, 1.0);
            let weight = (1.0 - norm_distance).powf(1.5);

            red += pixel[0] as f64 * weight;
            green += pixel[1] as f64 * weight;
            blue += pixel[2] as f64 * weight;
            
            total_weight += weight;
        }
    }

    if total_weight == 0.0 {
        return [0, 0, 0]
    }

    let r = red / total_weight;
    let g = green / total_weight;
    let b = blue / total_weight;

    let max_channel = r.max(g).max(b);
    let min_channel = r.min(g).min(b);

    let saturation = if max_channel > 0.0 {
        (max_channel - min_channel) / max_channel
    } else {
        0.0
    };

    let saturation_boost = 1.3;

    let r = (max_channel + (r - max_channel) * saturation_boost)
        .clamp(0.0, 255.0);
    let g = (max_channel + (g - max_channel) * saturation_boost)
        .clamp(0.0, 255.0);
    let b = (max_channel + (b - max_channel) * saturation_boost)
        .clamp(0.0, 255.0);

    let brightness = 0.2126 * r + 0.7152 * g + 0.0722 * b;

    let normalized = (brightness / 255.0).clamp(0.0, 1.0);

    let gray_factor = (1.0 - saturation / 0.5)
        .clamp(0.0, 1.0).powf(0.5);
    
    let gray_darkening = (normalized / 0.5).powf(1.5);
    
    let factor = if normalized < 0.5 && saturation < 0.5 {
        1.0 - gray_factor * (1.0 - gray_darkening)
    } else {
        1.0
    };

    


    let final_r = r * factor * RED_GAIN;
    let mut final_g = g * factor * GREEN_GAIN;
    let final_b = b * factor * BLUE_GAIN;

    // if final_r > final_g && final_g > final_b
    //     && final_g / final_r > 0.35
    //     && final_g / final_r > 0.85
    //     && final_b / final_r > 0.35 {
        
    //     let orange_strength = 
    //         ((final_g / final_r - 0.35) / 0.50).clamp(0.0, 1.0);
    //     final_g *= 1.0 - 0.20 * orange_strength;
    // }

    [
        final_r.round().clamp(0.0, 255.0) as u8,
        final_g.round().clamp(0.0, 255.0) as u8,
        final_b.round().clamp(0.0, 255.0) as u8,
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
            frame, Edge::Left, sample_width,
            x_start, sample_width, y_start, y_end);
    }

    // Top leds
    for led in 0..LED_TOP {
        let x_start = led * frame.width / LED_TOP;
        let x_end = (led + 1) * frame.width / LED_TOP;

        let y_start = 0;

        colors[LED_LEFT + led] = average_segment(
            frame, Edge::Top, sample_height, 
            x_start, x_end, y_start, sample_height);
    }

    // Right leds
    for led in 0..LED_RIGHT {
        let y_start = led * frame.height / LED_RIGHT;
        let y_end = (led + 1) * frame.height / LED_RIGHT;
        let x_start = frame.width - sample_width;

        colors[LED_LEFT + LED_TOP + led] = average_segment(
            frame, Edge::Right, sample_width, 
            x_start, frame.width, y_start, y_end);
    }

    match STRIP_DIRECTION {
        StripDirection::LeftToRight => {}
        StripDirection::RightToLeft => {
            colors.reverse();
        }
    }

    colors
}
use crate::pipewire::screen_capture::Frame;
use crate::blinkstick::controller::{
    StripDirection,
    LED_COUNT,
    LED_LEFT,
    LED_TOP,
    LED_RIGHT,
    STRIP_DIRECTION,
};

pub fn process_frame(frame: &Frame) -> [[u8; 3]; LED_COUNT] {
    let mut colors = [[0u8; 3]; LED_COUNT];
    let sample_height = 400.min(frame.height);
    let sample_width = 400.min(frame.width);

    for led in 0..LED_LEFT {
        let y_start = frame.height - ((led + 1) * frame.height / LED_LEFT);
        let y_end = frame.height - (led * frame.height / LED_LEFT);
        let x_start = 0;

        let mut red: u64 = 0;
        let mut green: u64 = 0;
        let mut blue: u64 = 0;
        let mut count: u64 = 0;

        for x in x_start..sample_width {
            for y in y_start..y_end {
                let pixel = frame.get_pixel(x, y);

                red += pixel[0] as u64;
                green += pixel[1] as u64;
                blue += pixel[2] as u64;

                count += 1;
            }
        }

        if count > 0 {
            colors[led] = [
                (red / count) as u8,
                (green / count) as u8,
                (blue / count) as u8,
            ];
        }
    }

    for led in 0..LED_TOP {
        let x_start = led * frame.width / LED_TOP;
        let x_end = (led + 1) * frame.width / LED_TOP;

        let y_start = 0;

        let mut red: u64 = 0;
        let mut green: u64 = 0;
        let mut blue: u64 = 0;
        let mut count: u64 = 0;

        for y in y_start..sample_height {
            for x in x_start..x_end {
                let pixel = frame.get_pixel(x, y);

                red += pixel[0] as u64;
                green += pixel[1] as u64;
                blue += pixel[2] as u64;

                count += 1;
            }
        }

        if count > 0 {
            colors[LED_LEFT + led] = [
                (red / count) as u8,
                (green / count) as u8,
                (blue / count) as u8,
            ];
        }
    }

    for led in 0..LED_RIGHT {
        let y_start = led * frame.height / LED_RIGHT;
        let y_end = (led + 1) * frame.height / LED_RIGHT;
        let x_start = frame.width - sample_width;

        let mut red: u64 = 0;
        let mut green: u64 = 0;
        let mut blue: u64 = 0;
        let mut count: u64 = 0;

        for x in x_start..frame.width {
            for y in y_start..y_end {
                let pixel = frame.get_pixel(x, y);

                red += pixel[0] as u64;
                green += pixel[1] as u64;
                blue += pixel[2] as u64;

                count += 1;
            }
        }

        if count > 0 {
            colors[LED_LEFT + LED_TOP + led] = [
                (red / count) as u8,
                (green / count) as u8,
                (blue / count) as u8,
            ];
        }
    }

    match STRIP_DIRECTION {
        StripDirection::LeftToRight => {}
        StripDirection::RightToLeft => {
            colors.reverse();
        }
    }

    colors
}
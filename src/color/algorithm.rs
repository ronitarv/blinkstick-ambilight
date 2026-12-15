use crate::pipewire::screen_capture::Frame;
use crate::blinkstick::controller::LED_COUNT;

pub fn process_frame(frame: &Frame) -> [[u8; 3]; LED_COUNT] {
    let mut colors = [[0u8; 3]; LED_COUNT];
    let sample_height = 400.min(frame.height);

    for led in 0..LED_COUNT {
        let x_start = led * frame.width / LED_COUNT;
        let x_end = (led + 1) * frame.width / LED_COUNT;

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
            colors[led] = [
                (red / count) as u8,
                (green / count) as u8,
                (blue / count) as u8,
            ];
        }
    }

    colors
}
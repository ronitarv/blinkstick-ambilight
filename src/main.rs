mod capture;
mod color;
mod blinkstick;

use capture::frame::Frame;
use std::{sync::mpsc};

// const TARGET_FPS: u64 = 30;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let controller = blinkstick::controller::Controller::new()?;
    let (frame_tx, frame_rx) = mpsc::channel::<Frame>();

    std::thread::spawn(move || {
        // let frame_interval = Duration::from_secs_f64(
        //     1.0 / TARGET_FPS as f64);
        // let mut next_update = Instant::now();
        
        while let Ok(mut frame) = frame_rx.recv() {
            // let now = Instant::now();

            // if now < next_update {
            //     std::thread::sleep(next_update - now);
            // }

            while let Ok(newer_frame) = frame_rx.try_recv() {
                frame = newer_frame;
            }

            let colors = color::algorithm::process_frame(&frame);

            if let Err(error) = controller.set_all(&colors) {
                eprintln!("Error setting colors: {error}");
            }

            // next_update = Instant::now() + frame_interval
        }
    });

    #[cfg(target_os = "linux")] {
        let runtime = tokio::runtime::Runtime::new()?;
        runtime.block_on(capture::linux::start(frame_tx))?;
    }

    #[cfg(target_os = "windows")] {
        capture::windows::start(frame_tx)?;
    }

    Ok(())
}
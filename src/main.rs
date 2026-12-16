mod capture;
mod color;
mod blinkstick;

use capture::frame::Frame;
use std::sync::mpsc;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let controller = blinkstick::controller::Controller::new()?;
    let (frame_tx, frame_rx) = mpsc::channel::<Frame>();

    std::thread::spawn(move || {
        while let Ok(mut frame) = frame_rx.recv() {
            while let Ok(newer_frame) = frame_rx.try_recv() {
                frame = newer_frame;
            }

            let colors = color::algorithm::process_frame(&frame);

            // let start = std::time::Instant::now();

            if let Err(error) = controller.set_all(&colors) {
                eprintln!("Error setting colors: {error}");
            }

            // println!("LED update time: {:?}", start.elapsed());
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
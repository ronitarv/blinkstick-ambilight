mod pipewire;
mod color;
mod blinkstick;

use pipewire::screen_capture::Frame;
use std::sync::mpsc;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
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

    pipewire::screen_capture::start(frame_tx).await?;

    Ok(())
}
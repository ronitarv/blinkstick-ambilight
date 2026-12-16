use std::{
    error::Error, 
    sync::mpsc::Sender,
};

use windows_capture::{
    capture::{Context, GraphicsCaptureApiHandler}, 
    frame::Frame as WindowsFrame, 
    graphics_capture_api::InternalCaptureControl, 
    monitor::Monitor, 
    settings::{
        ColorFormat, 
        CursorCaptureSettings, 
        DirtyRegionSettings, 
        DrawBorderSettings, 
        MinimumUpdateIntervalSettings, 
        SecondaryWindowSettings, 
        Settings,
    },
};

use super::frame::{
    Frame, 
    PixelFormat
};

struct Capture {
    sender: Sender<Frame>,
}

impl GraphicsCaptureApiHandler for Capture {
    type Flags = Sender<Frame>;
    type Error = Box<dyn Error + Send + Sync>;

    fn new(ctx: Context<Self::Flags>) -> Result<Self, Self::Error> {
        println!("Screen capture started");

        Ok(Self {
            sender: ctx.flags,
        })
    }

    fn on_frame_arrived(
        &mut self,
        frame: &mut WindowsFrame,
        capture_control: InternalCaptureControl,
    ) -> Result<(), Self::Error> {
        let width = frame.width() as usize;
        let height = frame.height() as usize;

        let mut buffer = frame.buffer()?;

        let stride = buffer.row_pitch() as usize;
        let pixels = buffer.as_raw_buffer().to_vec();

        drop(buffer);

        let captured_frame = Frame {
            width,
            height,
            stride,
            format: PixelFormat::BGRA,
            pixels,
        };

        if self.sender.send(captured_frame).is_err() {
            capture_control.stop();
        }

        Ok(())
    }

    fn on_closed(&mut self) -> Result<(), Self::Error> {
        println!("Screen capture closed");

        Ok(())
    }
}

pub fn start(sender: Sender<Frame>) -> Result<(), Box<dyn Error>> {
    let monitor = Monitor::primary()?;

    println!(
        "Capturing monitor: {}",
        monitor.name().unwrap_or_default()
    );

    let settings = Settings::new(
        monitor,
        CursorCaptureSettings::Default,
        DrawBorderSettings::WithoutBorder,
        SecondaryWindowSettings::Default,
        MinimumUpdateIntervalSettings::Default,
        DirtyRegionSettings::Default,
        ColorFormat::Bgra8,
        sender,
    );

    Capture::start(settings)?;

    Ok(())
}


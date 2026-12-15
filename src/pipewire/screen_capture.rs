use ashpd::{
    desktop::{
        screencast::{
            CursorMode,
            Screencast,
            SelectSourcesOptions,
            SourceType,
        },
        PersistMode,
    },
};

use pipewire::{
    context::ContextBox,
    main_loop::MainLoopBox,
    spa::{
        param::{
            video::{VideoFormat, VideoInfoRaw},
            ParamType,
        },
        pod::{
            Pod, 
            Value,
        },
    },
    stream::{StreamBox, StreamFlags},
};

use std::{
    error::Error,
    io::Cursor,
    os::fd::OwnedFd,
    sync::mpsc::Sender,
};

#[derive(Debug, Clone, Copy)]
pub enum PixelFormat {
    RGB,
    BGRx,
    BGRA,
    RGBx,
    RGBA,
}
pub struct Frame {
    pub width: usize,
    pub height: usize,
    pub stride: usize,
    pub format: PixelFormat,
    pub pixels: Vec<u8>,
}

impl Frame {
    pub fn get_pixel(&self, x: usize, y: usize) -> [u8; 3] {
        assert!(x < self.width && y < self.height);

        let bytes_per_pixel = match self.format {
            PixelFormat::RGB => 3,
            _ => 4,
        };

        let offset = y * self.stride + x * bytes_per_pixel;

        let (r, g, b) = match self.format {
            PixelFormat::RGB => (
                self.pixels[offset],
                self.pixels[offset+1],
                self.pixels[offset+2],
            ),
            PixelFormat::BGRx | PixelFormat::BGRA => (
                self.pixels[offset+2],
                self.pixels[offset+1],
                self.pixels[offset],
            ),
            PixelFormat::RGBx | PixelFormat::RGBA => (
                self.pixels[offset],
                self.pixels[offset+1],
                self.pixels[offset+2],
            ),
        };

        [r, g, b]
    }
}

struct CaptureData {
    format: VideoInfoRaw,
    pixel_format: Option<PixelFormat>,
    sender: Sender<Frame>,
}

async fn create_session() -> Result<(u32, OwnedFd), Box<dyn Error>> {
    let portal = Screencast::new().await?;
    let session = portal.create_session(Default::default()).await?;

    portal
        .select_sources(
            &session,
            SelectSourcesOptions::default()
                .set_cursor_mode(CursorMode::HIDDEN)
                .set_sources(SourceType::MONITOR)
                .set_multiple(false)
                .set_persist_mode(PersistMode::DoNot),
        )
        .await?;

    let response =  portal
        .start(
            &session,
            None,
            Default::default(),
        )
        .await?
        .response()?;

    let node_id = response
        .streams()
        .first()
        .ok_or("No monitor selected")?
        .pipe_wire_node_id();

    let remote_fd = portal
        .open_pipe_wire_remote(&session, Default::default())
        .await?;

    Ok((node_id, remote_fd))
}

pub async fn start(
    sender: Sender<Frame>,
) -> Result<(), Box<dyn Error>> {
    let (node_id, remote_fd) = create_session().await?;

    pipewire::init();

    let mainloop = MainLoopBox::new(None)?;
    let context = ContextBox::new(&mainloop.loop_(), None)?;
    let core = context.connect_fd(remote_fd, None)?;

    let stream = StreamBox::new(
        &core,
        "ambilight-screen-capture",
        pipewire::properties::properties! {
            *pipewire::keys::MEDIA_TYPE => "Video",
            *pipewire::keys::MEDIA_CATEGORY => "Capture",
            *pipewire::keys::MEDIA_ROLE => "Screen",
        }
    )?;

    let user_data = CaptureData {
        format: VideoInfoRaw::default(),
        pixel_format: None,
        sender,
    };

    let _listener = stream
        .add_local_listener_with_user_data(user_data)
        .state_changed(|_, _, old, new| {
            println!("PipeWire: {old:?} -> {new:?}");
        })
        .param_changed(|_, data, id, param| {
            if id != ParamType::Format.as_raw() {
                return;
            }

            let Some(param) = param else {
                return;
            };

            if data.format.parse(param).is_ok() {
                let format = match data.format.format() {
                    VideoFormat::BGRx => PixelFormat::BGRx,
                    VideoFormat::BGRA => PixelFormat::BGRA,
                    VideoFormat::RGBx => PixelFormat::RGBx,
                    VideoFormat::RGBA => PixelFormat::RGBA,
                    VideoFormat::RGB => PixelFormat::RGB,
                    format => {
                        eprintln!("Unexpected video format: {format:?}");
                        return;
                    }
                };

                data.pixel_format = Some(format);

                let size = data.format.size();

                println!(
                    "Capture resolution {}x{}",
                    size.width,
                    size.height
                )
            }
        })
        .process(|stream, data| {
            let Some(mut buffer) = stream.dequeue_buffer() else {
                return;
            };

            let Some(video_data) = buffer.datas_mut().first_mut() else {
                return;
            };

            let chunk = video_data.chunk();
            let offset = chunk.offset() as usize;
            let size = chunk.size() as usize;
            let stride = chunk.stride();

            let Some(bytes) = video_data.data() else {
                return;
            };

            let width = data.format.size().width as usize;
            let height = data.format.size().height as usize;

            if stride <= 0 
                || (stride as usize) < width * 3 
                || offset + size > bytes.len()
                || size < (stride as usize) * height {
                return;
            }

            let pixels = bytes[offset..offset + size].to_vec();

            let Some(format) = data.pixel_format else {
                return;
            };

            let frame = Frame {
                width,
                height,
                stride: stride as usize,
                format,
                pixels,
            };

            let _ = data.sender.send(frame);
        })
        .register()?;

    let format = pipewire::spa::pod::object!(
        pipewire::spa::utils::SpaTypes::ObjectParamFormat,
        pipewire::spa::param::ParamType::EnumFormat,
        pipewire::spa::pod::property!(
            pipewire::spa::param::format::FormatProperties::MediaType,
            Id,
            pipewire::spa::param::format::MediaType::Video
        ),
        pipewire::spa::pod::property!(
            pipewire::spa::param::format::FormatProperties::MediaSubtype,
            Id,
            pipewire::spa::param::format::MediaSubtype::Raw
        ),
        pipewire::spa::pod::property!(
            pipewire::spa::param::format::FormatProperties::VideoFormat,
            Choice,
            Enum,
            Id,
            VideoFormat::BGRx,
            VideoFormat::BGRx,
            VideoFormat::BGRA,
            VideoFormat::RGBx,
            VideoFormat::RGBA,
            VideoFormat::RGB,
        ),
    );

    let values = pipewire::spa::pod::serialize::PodSerializer::serialize(
        Cursor::new(Vec::new()),
        &Value::Object(format),
    )?
    .0
    .into_inner();

    let mut params = [
        Pod::from_bytes(&values).ok_or("Failed to parse PipeWire format POD")?
    ];

    stream.connect(
        pipewire::spa::utils::Direction::Input,
        Some(node_id),
        StreamFlags::AUTOCONNECT | StreamFlags::MAP_BUFFERS,
        &mut params,
    )?;

    println!("Screen capture started.");

    mainloop.run();

    Ok(())
}
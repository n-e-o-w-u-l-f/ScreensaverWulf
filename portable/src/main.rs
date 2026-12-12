#![cfg_attr(windows, windows_subsystem = "windows")]

use std::time::{Duration, Instant};

use sdl2::{event::Event, pixels::Color, rect::Rect, render::Canvas, video::Window};

mod engine {
    pub const FRAME_RATE: u32 = 120;
}

#[path = "../../src/neowulf.rs"]
#[allow(dead_code)]
mod neowulf;
#[path = "../../src/vt.rs"]
#[allow(dead_code)]
mod vt;

mod configure;
mod text;

#[derive(PartialEq)]
enum Mode {
    Fullscreen,
    Windowed,
    Configure,
    Preview(usize),
}

fn parse_mode() -> Result<Mode, String> {
    let mut args = std::env::args().skip(1);
    let Some(argument) = args.next() else {
        #[cfg(unix)]
        if let Ok(value) = std::env::var("XSCREENSAVER_WINDOW") {
            let xid = match value
                .strip_prefix("0x")
                .or_else(|| value.strip_prefix("0X"))
            {
                Some(hex) => usize::from_str_radix(hex, 16),
                None => value.parse(),
            }
            .map_err(|error| error.to_string())?;
            if xid == 0 {
                return Err("Invalid XScreenSaver window ID".into());
            }
            return Ok(Mode::Preview(xid));
        }
        return Ok(if cfg!(windows) {
            Mode::Configure
        } else {
            Mode::Fullscreen
        });
    };
    let argument = argument.to_ascii_lowercase();
    let (option, value) = argument.split_once(':').unwrap_or((&argument, ""));
    match option {
        "/s" | "-s" => Ok(Mode::Fullscreen),
        "--windowed" => Ok(Mode::Windowed),
        "/c" | "-c" | "--configure" => Ok(Mode::Configure),
        "/p" | "-p" => {
            let value = if value.is_empty() {
                args.next().ok_or("Preview requires a window handle")?
            } else {
                value.to_owned()
            };
            let handle = value.parse::<usize>().map_err(|error| error.to_string())?;
            if handle == 0 {
                return Err("Invalid preview window handle".into());
            }
            Ok(Mode::Preview(handle))
        }
        _ => Err(format!("Unknown option {option}")),
    }
}

fn draw(
    canvas: &mut Canvas<Window>,
    cells: &[vt::Cell],
    cols: u32,
    w: u32,
    h: u32,
) -> Result<(), String> {
    canvas.set_draw_color(Color::BLACK);
    canvas.clear();
    for (index, cell) in cells.iter().enumerate() {
        let x = index as u32 % cols * w;
        let y = index as u32 / cols * h;
        if cell.bg != [0; 3] {
            canvas.set_draw_color(Color::RGB(cell.bg[0], cell.bg[1], cell.bg[2]));
            canvas.fill_rect(Rect::new(x as i32, y as i32, w, h))?;
        }
        let (dx, dy, width, height) = match cell.ch {
            ' ' => continue,
            '▀' => (0, 0, w, h / 2),
            '▄' => (0, h / 2, w, h - h / 2),
            '·' => (w / 2, h / 2, 1, 1),
            '─' => (0, h / 2, w, 1),
            '┊' => (w / 2, 1, 1, h - 2),
            '◆' => (w / 4, h / 4, w / 2, h / 2),
            _ => (0, 0, w, h),
        };
        canvas.set_draw_color(Color::RGB(cell.fg[0], cell.fg[1], cell.fg[2]));
        canvas.fill_rect(Rect::new((x + dx) as i32, (y + dy) as i32, width, height))?;
    }
    canvas.present();
    Ok(())
}

fn run() -> Result<(), String> {
    let mode = parse_mode()?;
    #[cfg(unix)]
    if matches!(mode, Mode::Preview(_)) {
        sdl2::hint::set_with_priority("SDL_VIDEODRIVER", "x11", &sdl2::hint::Hint::Override);
    }
    let sdl = sdl2::init()?;
    let video = sdl.video()?;
    if matches!(mode, Mode::Preview(_))
        && video.current_video_driver() != if cfg!(windows) { "windows" } else { "x11" }
    {
        return Err("The host window requires the Windows or X11 video driver".into());
    }
    let path = text::config_path();
    if mode == Mode::Configure {
        let path = path.ok_or("Kein Konfigurationsverzeichnis gefunden")?;
        return configure::edit(&sdl, &video, &path);
    }
    let settings = path
        .and_then(|path| text::Settings::load(&path).ok())
        .unwrap_or_default();
    let art = settings.art(&text::Fonts::load()?);
    let mut builder = video.window("ScreensaverWulf", 960, 540);
    builder.position_centered().resizable();
    let window = match mode {
        Mode::Preview(handle) => preview(&video, handle)?,
        Mode::Fullscreen => builder
            .fullscreen_desktop()
            .borderless()
            .build()
            .map_err(|error| error.to_string())?,
        _ => builder.build().map_err(|error| error.to_string())?,
    };
    if mode == Mode::Fullscreen {
        sdl.mouse().show_cursor(false);
    }
    let mut canvas = window
        .into_canvas()
        .software()
        .build()
        .map_err(|error| error.to_string())?;
    let mut events = sdl.event_pump()?;
    let started = Instant::now();
    let mut next = started;
    let interval = Duration::from_secs_f64(1.0 / f64::from(engine::FRAME_RATE));
    let mut geometry = (0, 0);
    let mut cells = Vec::new();
    let mut sequence = neowulf::Sequence::new(&art, 1, 1, None);
    loop {
        for event in events.poll_iter() {
            match event {
                Event::Quit { .. } => return Ok(()),
                Event::KeyDown { .. }
                | Event::MouseButtonDown { .. }
                | Event::MouseWheel { .. }
                    if !matches!(mode, Mode::Preview(_)) =>
                {
                    return Ok(());
                }

                Event::MouseMotion { xrel, yrel, .. }
                    if mode == Mode::Fullscreen
                        && started.elapsed() > Duration::from_millis(500)
                        && (xrel != 0 || yrel != 0) =>
                {
                    return Ok(());
                }
                _ => {}
            }
        }
        let (width, height) = canvas.output_size()?;
        let w = (width / 200).max(2);
        let h = w * 2;
        let cols = (width / w).max(1);
        let rows = (height / h).max(1);
        if geometry != (cols, rows) {
            geometry = (cols, rows);
            cells = vec![vt::Cell::default(); (cols * rows) as usize];
            sequence = neowulf::Sequence::new(&art, cols as i32, rows as i32, None);
        }
        let now = Instant::now();
        if now >= next {
            let ticks =
                (now.duration_since(next).as_nanos() / interval.as_nanos() + 1).min(8) as u32;
            for _ in 0..ticks {
                sequence.advance();
            }
            sequence.render(&mut cells);
            draw(&mut canvas, &cells, cols, w, h)?;
            next = (next + interval * ticks).max(now);
        }
        std::thread::sleep(next.saturating_duration_since(Instant::now()));
    }
}

fn preview(video: &sdl2::VideoSubsystem, handle: usize) -> Result<Window, String> {
    let window = unsafe { sdl2::sys::SDL_CreateWindowFrom(handle as *const std::ffi::c_void) };
    if window.is_null() {
        return Err(sdl2::get_error());
    }
    // The caller owns the native window. SDL destroys only its wrapper.
    Ok(unsafe { Window::from_ll(video.clone(), window, std::ptr::null_mut()) })
}

fn main() -> Result<(), String> {
    run()
}

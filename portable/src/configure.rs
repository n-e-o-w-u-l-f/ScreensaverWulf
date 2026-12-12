use std::path::Path;

use sdl2::{
    Sdl, VideoSubsystem,
    event::Event,
    keyboard::{Keycode, Mod},
    pixels::Color,
    rect::Rect,
    render::{BlendMode, Canvas},
    video::Window,
};
use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

use crate::text::{
    Fonts, SUBTITLE_LIMIT, Settings, Style, TITLE_LIMIT, subtitle_valid, title_valid,
};

const BACKGROUND: Color = Color::RGB(16, 20, 28);
const PANEL: Color = Color::RGB(31, 39, 51);
const ACTIVE: Color = Color::RGB(54, 75, 96);
const INK: Color = Color::RGB(230, 238, 246);
const MUTED: Color = Color::RGB(172, 190, 207);
const FOCUS: Color = Color::RGB(120, 209, 250);

pub fn edit(sdl: &Sdl, video: &VideoSubsystem, path: &Path) -> Result<(), String> {
    let fonts = Fonts::load()?;
    let (mut settings, mut status) = match Settings::load(path) {
        Ok(settings) => (settings, String::new()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            (Settings::default(), String::new())
        }
        Err(error) => (
            Settings::default(),
            format!("Einstellungen konnten nicht geladen werden: {error}"),
        ),
    };
    settings.title_style = fonts.available(settings.title_style);
    settings.subtitle_style = fonts.available(settings.subtitle_style);
    let window = video
        .window("ScreensaverWulf · Texteinstellungen", 760, 600)
        .position_centered()
        .build()
        .map_err(|error| error.to_string())?;
    let mut canvas = window
        .into_canvas()
        .software()
        .build()
        .map_err(|error| error.to_string())?;
    canvas.set_blend_mode(BlendMode::Blend);
    let mut events = sdl.event_pump()?;
    let input = video.text_input();
    input.start();
    let mut focus = 0;
    let mut replace = false;
    loop {
        let message = if replace {
            "Der gesamte Feldinhalt ist ausgewählt."
        } else {
            &status
        };
        paint(&mut canvas, &fonts, &settings, focus, message)?;
        let event = events.wait_event();
        let mut save = false;
        match event {
            Event::Quit { .. }
            | Event::KeyDown {
                keycode: Some(Keycode::Escape),
                ..
            } => return Ok(()),
            Event::KeyDown {
                keycode: Some(Keycode::Tab),
                keymod,
                ..
            } => {
                replace = false;
                let direction = if keymod.intersects(Mod::LSHIFTMOD | Mod::RSHIFTMOD) {
                    -1
                } else {
                    1
                };
                loop {
                    focus = (focus as i32 + direction).rem_euclid(7) as usize;
                    if settings.two_lines || !matches!(focus, 3 | 4) {
                        break;
                    }
                }
            }
            Event::KeyDown {
                keycode: Some(Keycode::Return | Keycode::KpEnter),
                ..
            } => {
                if focus == 6 {
                    return Ok(());
                }
                save = true;
            }
            Event::KeyDown {
                keycode: Some(key @ (Keycode::Left | Keycode::Right)),
                ..
            } => {
                match focus {
                    0 => settings.two_lines = !settings.two_lines,
                    2 => {
                        settings.title_style =
                            next_style(&fonts, settings.title_style, key == Keycode::Left)
                    }
                    4 => {
                        settings.subtitle_style =
                            next_style(&fonts, settings.subtitle_style, key == Keycode::Left)
                    }
                    _ => {}
                }
                status.clear();
            }
            Event::TextInput { text, .. } => {
                if focus == 0 && matches!(text.as_str(), "1" | "2") {
                    settings.two_lines = text == "2";
                    status.clear();
                } else {
                    append(&mut settings, focus, &text, &mut replace, &mut status);
                }
            }
            Event::KeyDown {
                keycode: Some(Keycode::V),
                keymod,
                ..
            } if keymod.intersects(Mod::LCTRLMOD | Mod::RCTRLMOD) => {
                if let Ok(clipboard) = video.clipboard().clipboard_text() {
                    append(&mut settings, focus, &clipboard, &mut replace, &mut status);
                }
            }
            Event::KeyDown {
                keycode: Some(Keycode::A),
                keymod,
                ..
            } if keymod.intersects(Mod::LCTRLMOD | Mod::RCTRLMOD) => {
                replace = field(&mut settings, focus).is_some();
            }
            Event::KeyDown {
                keycode: Some(Keycode::Backspace | Keycode::Delete),
                ..
            } => {
                if let Some(value) = field(&mut settings, focus) {
                    if replace {
                        value.clear();
                        replace = false;
                    } else if let Some((index, _)) = value.grapheme_indices(true).next_back() {
                        value.truncate(index);
                    }
                    status.clear();
                }
            }
            Event::MouseButtonDown {
                x,
                y,
                mouse_btn: sdl2::mouse::MouseButton::Left,
                ..
            } => {
                replace = false;
                let point = (x, y);
                if mode_button(0).contains_point(point) {
                    focus = 0;
                    settings.two_lines = false;
                    status.clear();
                } else if mode_button(1).contains_point(point) {
                    focus = 0;
                    settings.two_lines = true;
                    status.clear();
                } else if title_box().contains_point(point) {
                    focus = 1;
                } else if settings.two_lines && subtitle_box().contains_point(point) {
                    focus = 3;
                } else if save_button().contains_point(point) {
                    focus = 5;
                    save = true;
                } else if cancel_button().contains_point(point) {
                    return Ok(());
                } else {
                    for (index, style) in fonts.styles().enumerate() {
                        if style_button(184, index).contains_point(point) {
                            settings.title_style = style;
                            focus = 2;
                        } else if settings.two_lines
                            && style_button(308, index).contains_point(point)
                        {
                            settings.subtitle_style = style;
                            focus = 4;
                        }
                    }
                }
            }
            _ => {}
        }
        if save {
            if settings.title.is_empty() {
                status = "Gib ein Wort für die Hauptzeile ein.".into();
                focus = 1;
            } else if settings.two_lines && settings.subtitle.trim().is_empty() {
                status = "Gib einen Untertitel ein oder wähle eine Zeile.".into();
                focus = 3;
            } else {
                match settings.save(path) {
                    Ok(()) => return Ok(()),
                    Err(error) => status = format!("Speichern fehlgeschlagen: {error}"),
                }
            }
        }
    }
}

fn next_style(fonts: &Fonts, style: Style, previous: bool) -> Style {
    let styles: Vec<_> = fonts.styles().collect();
    let index = styles
        .iter()
        .position(|&candidate| candidate == style)
        .unwrap_or(0);
    let offset = if previous { styles.len() - 1 } else { 1 };
    styles[(index + offset) % styles.len()]
}

fn field(settings: &mut Settings, focus: usize) -> Option<&mut String> {
    match focus {
        1 => Some(&mut settings.title),
        3 if settings.two_lines => Some(&mut settings.subtitle),
        _ => None,
    }
}

fn append(
    settings: &mut Settings,
    focus: usize,
    input: &str,
    replace: &mut bool,
    status: &mut String,
) {
    let Some(value) = field(settings, focus) else {
        return;
    };
    let prefix = if *replace { "" } else { value.as_str() };
    let updated: String = prefix.chars().chain(input.chars()).nfc().collect();
    if if focus == 1 {
        title_valid(&updated)
    } else {
        subtitle_valid(&updated)
    } {
        *value = updated;
        *replace = false;
        status.clear();
    } else {
        *status = if focus == 1 {
            "Die Hauptzeile erlaubt ein Wort mit bis zu 13 Buchstaben."
        } else {
            "Der Untertitel erlaubt bis zu 36 Zeichen in einer Zeile."
        }
        .into();
    }
}

fn mode_button(index: usize) -> Rect {
    Rect::new(32 + index as i32 * 128, 69, 118, 34)
}
fn title_box() -> Rect {
    Rect::new(32, 139, 696, 37)
}
fn subtitle_box() -> Rect {
    Rect::new(32, 263, 696, 37)
}
fn style_button(y: i32, index: usize) -> Rect {
    Rect::new(32 + index as i32 * 122, y, 112, 31)
}
fn save_button() -> Rect {
    Rect::new(593, 545, 135, 35)
}
fn cancel_button() -> Rect {
    Rect::new(450, 545, 135, 35)
}

fn paint(
    canvas: &mut Canvas<Window>,
    fonts: &Fonts,
    settings: &Settings,
    focus: usize,
    status: &str,
) -> Result<(), String> {
    canvas.set_draw_color(BACKGROUND);
    canvas.clear();
    label(canvas, fonts, "Texteinstellungen", (32, 44), 27.0, INK)?;
    for (index, name) in ["Eine Zeile", "Zwei Zeilen"].into_iter().enumerate() {
        let selected = settings.two_lines == (index == 1);
        button(
            canvas,
            fonts,
            mode_button(index),
            name,
            selected,
            focus == 0 && selected,
        )?;
    }
    let heading = format!(
        "Hauptzeile   {}/{}",
        settings.title.graphemes(true).count(),
        TITLE_LIMIT
    );
    label(canvas, fonts, &heading, (32, 131), 16.0, MUTED)?;
    button(
        canvas,
        fonts,
        title_box(),
        &settings.title,
        false,
        focus == 1,
    )?;
    for (index, style) in fonts.styles().enumerate() {
        let selected = settings.title_style == style;
        button(
            canvas,
            fonts,
            style_button(184, index),
            style.label(),
            selected,
            focus == 2 && selected,
        )?;
    }
    if settings.two_lines {
        let heading = format!(
            "Untertitel   {}/{}",
            settings.subtitle.graphemes(true).count(),
            SUBTITLE_LIMIT
        );
        label(canvas, fonts, &heading, (32, 255), 16.0, MUTED)?;
        button(
            canvas,
            fonts,
            subtitle_box(),
            &settings.subtitle,
            false,
            focus == 3,
        )?;
        for (index, style) in fonts.styles().enumerate() {
            let selected = settings.subtitle_style == style;
            button(
                canvas,
                fonts,
                style_button(308, index),
                style.label(),
                selected,
                focus == 4 && selected,
            )?;
        }
    }
    label(canvas, fonts, "Vorschau", (32, 369), 16.0, MUTED)?;
    let preview = Rect::new(32, 378, 696, 137);
    canvas.set_draw_color(Color::BLACK);
    canvas.fill_rect(preview)?;
    let art = settings.art(fonts);
    let rows: Vec<_> = art.lines().collect();
    let width = rows
        .iter()
        .map(|row| row.chars().count())
        .max()
        .unwrap_or(1) as u32;
    let scale = ((preview.width() - 24) / width)
        .min((preview.height() - 24) / (rows.len() as u32 * 2))
        .max(1);
    let left = preview.x() + (preview.width() as i32 - (width * scale) as i32) / 2;
    let top = preview.y() + (preview.height() as i32 - (rows.len() as u32 * scale * 2) as i32) / 2;
    canvas.set_clip_rect(preview);
    canvas.set_draw_color(FOCUS);
    for (y, row) in rows.iter().enumerate() {
        for (x, symbol) in row.chars().enumerate() {
            let point = (
                left + (x as u32 * scale) as i32,
                top + (y as u32 * 2 * scale) as i32,
            );
            match symbol {
                '█' => canvas.fill_rect(Rect::new(point.0, point.1, scale, 2 * scale))?,
                '▀' => canvas.fill_rect(Rect::new(point.0, point.1, scale, scale))?,
                '▄' => {
                    canvas.fill_rect(Rect::new(point.0, point.1 + scale as i32, scale, scale))?
                }
                _ => {}
            }
        }
    }
    canvas.set_clip_rect(None);
    label(canvas, fonts, status, (32, 535), 13.0, FOCUS)?;
    button(
        canvas,
        fonts,
        cancel_button(),
        "Abbrechen",
        false,
        focus == 6,
    )?;
    button(canvas, fonts, save_button(), "Speichern", true, focus == 5)?;
    canvas.present();
    Ok(())
}

fn button(
    canvas: &mut Canvas<Window>,
    fonts: &Fonts,
    bounds: Rect,
    text: &str,
    selected: bool,
    focused: bool,
) -> Result<(), String> {
    canvas.set_draw_color(if selected { ACTIVE } else { PANEL });
    canvas.fill_rect(bounds)?;
    if focused {
        canvas.set_draw_color(FOCUS);
        canvas.draw_rect(bounds)?;
    }
    canvas.set_clip_rect(bounds);
    label(
        canvas,
        fonts,
        text,
        (bounds.x() + 10, bounds.y() + bounds.height() as i32 / 2 + 5),
        15.0,
        INK,
    )?;
    canvas.set_clip_rect(None);
    Ok(())
}

fn label(
    canvas: &mut Canvas<Window>,
    fonts: &Fonts,
    text: &str,
    (left, baseline): (i32, i32),
    size: f32,
    ink: Color,
) -> Result<(), String> {
    let mut result = Ok(());
    fonts.glyphs(text, Style::Mono, size, |pen, metrics, bitmap| {
        for (index, &alpha) in bitmap.iter().enumerate() {
            if alpha > 0 && result.is_ok() {
                let x = left + pen + metrics.xmin + (index % metrics.width) as i32;
                let y = baseline - metrics.ymin - metrics.height as i32
                    + (index / metrics.width) as i32;
                canvas.set_draw_color(Color::RGBA(ink.r, ink.g, ink.b, alpha));
                result = canvas.draw_point((x, y));
            }
        }
    });
    result
}

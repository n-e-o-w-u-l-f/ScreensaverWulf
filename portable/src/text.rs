use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

use fontdue::{Font, FontSettings, Metrics};
use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

pub const TITLE_LIMIT: usize = 13;
pub const SUBTITLE_LIMIT: usize = 36;
const ORIGINAL: &str = include_str!("../../assets/neowulf.txt");

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    Fraktur,
    Condensed,
    Mono,
    Tannenberg,
}

impl Style {
    pub const ALL: [Self; 4] = [Self::Fraktur, Self::Condensed, Self::Mono, Self::Tannenberg];

    pub fn label(self) -> &'static str {
        match self {
            Self::Fraktur => "Fraktur",
            Self::Condensed => "Kompakt",
            Self::Mono => "Monospace",
            Self::Tannenberg => "Tannenberg",
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Fraktur => "fraktur",
            Self::Condensed => "condensed",
            Self::Mono => "mono",
            Self::Tannenberg => "tannenberg",
        }
    }
}

pub struct Fonts {
    built_in: [Font; 3],
    tannenberg: Option<Font>,
}

impl Fonts {
    pub fn load() -> Result<Self, String> {
        fn load(bytes: &'static [u8]) -> Result<Font, String> {
            Font::from_bytes(bytes, FontSettings::default()).map_err(str::to_owned)
        }

        let tannenberg = config_path()
            .and_then(|path| fs::read(path.with_file_name("TannenbergFettUNZ1.ttf")).ok())
            .and_then(|data| Font::from_bytes(data, FontSettings::default()).ok());
        Ok(Self {
            built_in: [
                load(include_bytes!(
                    "../../assets/fonts/UnifrakturMaguntia-Book.ttf"
                ))?,
                load(include_bytes!(
                    "../../assets/fonts/BarlowCondensed-Bold.ttf"
                ))?,
                load(include_bytes!("../../assets/fonts/IBMPlexMono-Regular.ttf"))?,
            ],
            tannenberg,
        })
    }

    pub fn styles(&self) -> impl Iterator<Item = Style> {
        Style::ALL
            .into_iter()
            .filter(|&style| style != Style::Tannenberg || self.tannenberg.is_some())
    }

    pub fn available(&self, style: Style) -> Style {
        if style == Style::Tannenberg && self.tannenberg.is_none() {
            Style::Fraktur
        } else {
            style
        }
    }

    pub fn font(&self, style: Style) -> &Font {
        match self.available(style) {
            Style::Tannenberg => self.tannenberg.as_ref().unwrap(),
            builtin => &self.built_in[builtin as usize],
        }
    }

    pub fn glyphs(
        &self,
        text: &str,
        style: Style,
        size: f32,
        mut add: impl FnMut(i32, Metrics, &[u8]),
    ) -> i32 {
        let font = self.font(style);
        let fallback = self.font(Style::Mono);
        let mut x = 0.0_f32;
        for cluster in text.graphemes(true) {
            let can_render =
                |ch| font.lookup_glyph_index(ch) != 0 || fallback.lookup_glyph_index(ch) != 0;
            let printable = if cluster.chars().all(can_render) {
                cluster
            } else {
                "?"
            };
            for ch in printable.chars() {
                let font = if font.lookup_glyph_index(ch) != 0 {
                    font
                } else {
                    fallback
                };
                let (metrics, bitmap) = font.rasterize(ch, size);
                add(x.round() as i32, metrics, &bitmap);
                x += metrics.advance_width;
            }
        }
        x.ceil() as i32
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Settings {
    pub title: String,
    pub subtitle: String,
    pub two_lines: bool,
    pub title_style: Style,
    pub subtitle_style: Style,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            title: "NeowulF".into(),
            subtitle: String::new(),
            two_lines: false,
            title_style: Style::Fraktur,
            subtitle_style: Style::Condensed,
        }
    }
}

pub fn title_valid(text: &str) -> bool {
    text.graphemes(true).count() <= TITLE_LIMIT
        && text.graphemes(true).all(|part| {
            let mut chars = part.chars();
            chars.next().is_some_and(char::is_alphabetic)
                && chars.all(unicode_normalization::char::is_combining_mark)
        })
}

pub fn subtitle_valid(text: &str) -> bool {
    text.graphemes(true).count() <= SUBTITLE_LIMIT
        && !text
            .chars()
            .any(|ch| ch.is_control() || matches!(ch, '\u{2028}' | '\u{2029}'))
}

pub fn config_path() -> Option<PathBuf> {
    let dir = if cfg!(windows) {
        env::var_os("APPDATA").map(PathBuf::from)
    } else {
        env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
    };
    Some(dir?.join("screensaverwulf").join("text.conf"))
}

impl Settings {
    pub fn load(path: &Path) -> io::Result<Self> {
        let contents = fs::read_to_string(path)?;
        let mut lines = contents.split_terminator('\n');
        let version = lines.next();
        let mode = lines.next();
        let title_style = lines.next();
        let subtitle_style = lines.next();
        let title = lines.next().unwrap_or_default();
        let subtitle = lines.next().unwrap_or_default();
        let style = |key| {
            Style::ALL
                .into_iter()
                .find(|style| Some(style.key()) == key)
        };
        match (version, mode, style(title_style), style(subtitle_style)) {
            (Some("v1"), Some(mode @ ("1" | "2")), Some(title_style), Some(subtitle_style))
                if lines.next().is_none()
                    && !title.is_empty()
                    && title_valid(title)
                    && subtitle_valid(subtitle)
                    && (mode == "1" || !subtitle.trim().is_empty()) =>
            {
                Ok(Self {
                    title: title.nfc().collect(),
                    subtitle: subtitle.nfc().collect(),
                    two_lines: mode == "2",
                    title_style,
                    subtitle_style,
                })
            }
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Ungültige Texteinstellungen",
            )),
        }
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        let directory = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
        fs::create_dir_all(directory)?;
        let temporary = directory.join(format!(".text.{}.tmp", std::process::id()));
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)?;
        let result = (|| {
            writeln!(
                file,
                "v1\n{}\n{}\n{}\n{}\n{}",
                if self.two_lines { 2 } else { 1 },
                self.title_style.key(),
                self.subtitle_style.key(),
                self.title,
                self.subtitle,
            )?;
            file.sync_all()?;
            drop(file);
            fs::rename(&temporary, path)
        })();
        if result.is_err() {
            let _ = fs::remove_file(temporary);
        }
        result
    }

    pub fn art(&self, fonts: &Fonts) -> String {
        if self == &Self::default() {
            return ORIGINAL.to_owned();
        }
        let title = rasterize(fonts, &self.title, self.title_style, 24.0);
        let subtitle = self
            .two_lines
            .then(|| rasterize(fonts, &self.subtitle, self.subtitle_style, 12.0));
        let width = title[0]
            .len()
            .max(subtitle.as_ref().map_or(0, |row| row[0].len()));
        let mut bitmap: Vec<_> = center(title, width).collect();
        if let Some(subtitle) = subtitle {
            bitmap.extend((0..4).map(|_| vec![false; width]));
            bitmap.extend(center(subtitle, width));
        }
        pack_blocks(&bitmap, width)
    }
}

fn center(bitmap: Vec<Vec<bool>>, width: usize) -> impl Iterator<Item = Vec<bool>> {
    bitmap.into_iter().map(move |row| {
        let mut centered = vec![false; width];
        let left = (width - row.len()) / 2;
        centered[left..left + row.len()].copy_from_slice(&row);
        centered
    })
}

fn pack_blocks(bitmap: &[Vec<bool>], width: usize) -> String {
    let mut art = String::new();
    for pair in bitmap.chunks(2) {
        for x in 0..width {
            let bottom = pair.get(1).is_some_and(|row| row[x]);
            art.push(match (pair[0][x], bottom) {
                (true, true) => '█',
                (true, false) => '▀',
                (false, true) => '▄',
                _ => ' ',
            });
        }
        art.push('\n');
    }
    art
}

fn rasterize(fonts: &Fonts, text: &str, style: Style, cap_height: f32) -> Vec<Vec<bool>> {
    let nominal_height = fonts.font(style).metrics('H', 48.0).height.max(1);
    let size = cap_height * 48.0 / nominal_height as f32;
    let mut ink = Vec::new();
    fonts.glyphs(text, style, size, |pen, metrics, bitmap| {
        for (index, &alpha) in bitmap.iter().enumerate() {
            if alpha >= 96 {
                ink.push((
                    pen + metrics.xmin + (index % metrics.width) as i32,
                    (index / metrics.width) as i32 - metrics.ymin - metrics.height as i32,
                ));
            }
        }
    });
    let x_min = ink.iter().map(|(x, _)| *x).min().unwrap_or(0);
    let y_min = ink.iter().map(|(_, y)| *y).min().unwrap_or(0);
    let x_max = ink.iter().map(|(x, _)| *x).max().unwrap_or(x_min);
    let y_max = ink.iter().map(|(_, y)| *y).max().unwrap_or(y_min);
    let mut bitmap = vec![vec![false; (x_max - x_min + 1) as usize]; (y_max - y_min + 1) as usize];
    for (x, y) in ink {
        bitmap[(y - y_min) as usize][(x - x_min) as usize] = true;
    }
    bitmap
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_grapheme_limits() {
        assert!(title_valid("Äbcdefghijklm"));
        assert!(!title_valid("abcdefghijklmn"));
        assert!(!title_valid("ein Wort"));
        assert!(!title_valid("Wulf1"));
        assert!(subtitle_valid(&"👩‍💻".repeat(36)));
        assert!(!subtitle_valid(&"👩‍💻".repeat(37)));
        assert!(!subtitle_valid("Titel\nUntertitel"));
    }

    #[test]
    fn renders_three_styles_and_half_height_subtitle() {
        let fonts = Fonts::load().unwrap();
        let rendered: Vec<_> = fonts
            .styles()
            .map(|style| rasterize(&fonts, "HHH", style, 24.0))
            .collect();
        assert_ne!(rendered[0], rendered[1]);
        assert_ne!(rendered[1], rendered[2]);
        for (style, title) in fonts.styles().zip(rendered) {
            let subtitle = rasterize(&fonts, "HHH", style, 12.0);
            assert!(title.len().abs_diff(2 * subtitle.len()) <= 2);
        }
        let two = Settings {
            title: "Hallo".into(),
            subtitle: "Welt! 123".into(),
            two_lines: true,
            ..Settings::default()
        };
        let one = Settings {
            two_lines: false,
            ..two.clone()
        };
        assert!(two.art(&fonts).lines().count() > one.art(&fonts).lines().count());
    }

    #[test]
    fn saves_and_replaces_preferences() {
        let folder =
            std::env::temp_dir().join(format!("screensaverwulf-test-{}", std::process::id()));
        let path = folder.join("text.conf");
        let settings = Settings::default();
        settings.save(&path).unwrap();
        assert_eq!(Settings::load(&path).unwrap(), settings);
        let settings = Settings {
            two_lines: true,
            subtitle: "Test – 42".into(),
            ..settings
        };
        settings.save(&path).unwrap();
        assert_eq!(Settings::load(&path).unwrap(), settings);
        fs::remove_dir_all(folder).unwrap();
    }
}

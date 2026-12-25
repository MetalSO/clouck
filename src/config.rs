use jiff::tz::TimeZone;
use std::{fs, io, path::PathBuf};

#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub ink: u32,
    pub paper: u32,
    pub size: i32,
    pub pinned: bool,
    pub zone: String,
    pub position: Option<(i32, i32)>,
    pub dimensions: (i32, i32),
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            ink: 0xfff7f6ef,
            paper: 0xe0191c20,
            size: 24,
            pinned: true,
            zone: String::new(),
            position: None,
            dimensions: (200, 76),
        }
    }
}

pub fn rgb(s: &str) -> Option<u32> {
    let s = s.trim();
    let s = s.strip_prefix('#').unwrap_or(s);
    (s.len() == 6 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| u32::from_str_radix(s, 16).ok())
        .flatten()
}

fn path() -> io::Result<PathBuf> {
    #[cfg(windows)]
    let root = dirs::data_local_dir();
    #[cfg(target_os = "macos")]
    let root = dirs::home_dir().map(|home| home.join("Library/Preferences"));
    #[cfg(not(any(windows, target_os = "macos")))]
    let root = dirs::config_dir();
    let root = root.ok_or_else(|| io::Error::other("No config directory"))?;
    Ok(root.join("Clouck").join("Clouck").join("config.xml"))
}

impl Settings {
    fn parse(xml: &str) -> Option<Self> {
        let doc = roxmltree::Document::parse(xml).ok()?;
        let root = doc.root_element();
        if !root.has_tag_name("ClouckConfig") {
            return None;
        }
        let field = |name: &str| {
            root.children()
                .find(|n| n.has_tag_name(name))
                .and_then(|n| n.text())
                .unwrap_or("")
                .trim()
        };
        let pair = |name: &str| -> Option<(i32, i32)> {
            let (a, b) = field(name).split_once(',')?;
            Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
        };
        let color = |name: &str| {
            let s = field(name).strip_prefix('#')?;
            match s.len() {
                6 => rgb(s).map(|v| v | 0xff000000),
                8 => u32::from_str_radix(s, 16).ok(),
                _ => None,
            }
        };
        let d = Self::default();
        let (w, h) = pair("WindowSize").unwrap_or(d.dimensions);
        let zone = field("TimeZone");
        Some(Self {
            ink: color("FontColor").unwrap_or(d.ink) | 0xff000000,
            paper: color("BackgroundColor").unwrap_or(d.paper),
            size: field("FontSize").parse().unwrap_or(d.size).clamp(8, 72),
            pinned: !field("AlwaysOnTop").eq_ignore_ascii_case("false"),
            position: pair("WindowPosition").filter(|p| *p != (-1, -1)),
            dimensions: (w.clamp(100, 4096), h.clamp(50, 2160)),
            zone: if TimeZone::get(zone).is_ok() {
                zone.into()
            } else {
                String::new()
            },
        })
    }
    pub fn load() -> io::Result<Self> {
        let file = path()?;
        match fs::read_to_string(&file) {
            Ok(xml) => Self::parse(&xml).map(Ok).unwrap_or_else(|| {
                fs::copy(&file, file.with_extension("invalid.xml"))?;
                Ok(Self::default())
            }),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e),
        }
    }
    fn xml(&self) -> String {
        let (x, y) = self.position.unwrap_or((-1, -1));
        let (w, h) = self.dimensions;
        format!(
            "<ClouckConfig>\n  <FontColor>#{:08x}</FontColor>\n  <BackgroundColor>#{:08x}</BackgroundColor>\n  <FontSize>{}</FontSize>\n  <AlwaysOnTop>{}</AlwaysOnTop>\n  <TimeZone>{}</TimeZone>\n  <WindowPosition>{x},{y}</WindowPosition>\n  <WindowSize>{w},{h}</WindowSize>\n</ClouckConfig>\n",
            self.ink, self.paper, self.size, self.pinned, self.zone
        )
    }
    pub fn save(&self) -> io::Result<()> {
        let file = path()?;
        fs::create_dir_all(file.parent().unwrap())?;
        let tmp = file.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&tmp, self.xml())?;
        fs::rename(tmp, file)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn legacy() {
        let s = Settings::parse(include_str!("../tests/legacy.xml")).unwrap();
        assert_eq!(
            (s.paper, s.dimensions, s.position),
            (0x96000000, (137, 59), Some((1236, 784)))
        );
        assert_eq!(s.zone, "");
    }
    #[test]
    fn roundtrip() {
        let s = Settings {
            pinned: false,
            zone: "Asia/Shanghai".into(),
            position: Some((-230, 80)),
            ..Settings::default()
        };
        assert_eq!(Settings::parse(&s.xml()), Some(s));
    }
    #[test]
    fn color_input() {
        assert_eq!(rgb(" #aB12cd "), Some(0xab12cd));
        assert_eq!(rgb("000000"), Some(0));
        for input in ["##123456", "abc", "ab123x", "+12345", "00112233"] {
            assert_eq!(rgb(input), None);
        }
    }
    #[test]
    fn invalid() {
        assert!(Settings::parse("<ClouckConfig>").is_none());
        let s = Settings::parse(
            "<ClouckConfig><TimeZone>bad</TimeZone><FontSize>100</FontSize></ClouckConfig>",
        )
        .unwrap();
        assert_eq!(s.zone, "");
        assert_eq!(s.size, 72);
    }
}

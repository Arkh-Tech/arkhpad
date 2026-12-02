use crate::{services::display_backend::DisplayBackend, themes::Theme};
use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Preferences {
    pub theme: Theme,
    pub zoom: u32,
    pub wrap: bool,
    pub line_numbers: bool,
    pub syntax_enabled: bool,
    pub display_backend: DisplayBackend,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            theme: Theme::default(),
            zoom: 100,
            wrap: true,
            line_numbers: false,
            syntax_enabled: true,
            display_backend: DisplayBackend::default(),
        }
    }
}

fn absolute_env(key: &str) -> Option<PathBuf> {
    env::var_os(key)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
}

pub fn config_path() -> Option<PathBuf> {
    let base = if cfg!(target_os = "windows") {
        absolute_env("APPDATA").or_else(|| absolute_env("LOCALAPPDATA"))
    } else if cfg!(target_os = "macos") {
        absolute_env("HOME").map(|home| home.join("Library/Application Support"))
    } else {
        absolute_env("XDG_CONFIG_HOME")
            .or_else(|| absolute_env("HOME").map(|home| home.join(".config")))
    };
    base.map(|dir| dir.join("arkhpad").join("preferences.conf"))
}

impl Preferences {
    fn parse(text: &str) -> Self {
        let mut preferences = Self::default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let value = value.trim();
            match key.trim() {
                "theme" => {
                    preferences.theme = match value {
                        "arkh-light" => Theme::Light,
                        "arkh-dark" => Theme::Dark,
                        "charm-light" => Theme::CharmLight,
                        "charm-dark" => Theme::CharmDark,
                        _ => continue,
                    };
                }
                "zoom" => {
                    if let Ok(zoom) = value.parse::<u32>()
                        && (50..=300).contains(&zoom)
                        && zoom.is_multiple_of(10)
                    {
                        preferences.zoom = zoom;
                    }
                }
                "wrap" => {
                    if let Ok(wrap) = value.parse::<bool>() {
                        preferences.wrap = wrap;
                    }
                }
                "line_numbers" => {
                    if let Ok(line_numbers) = value.parse::<bool>() {
                        preferences.line_numbers = line_numbers;
                    }
                }
                "syntax_enabled" => {
                    if let Ok(enabled) = value.parse::<bool>() {
                        preferences.syntax_enabled = enabled;
                    }
                }
                "display_backend" => {
                    if let Some(backend) = DisplayBackend::parse(value) {
                        preferences.display_backend = backend;
                    }
                }
                _ => {}
            }
        }
        preferences
    }

    fn encode(self) -> String {
        let theme = match self.theme {
            Theme::Light => "arkh-light",
            Theme::Dark => "arkh-dark",
            Theme::CharmLight => "charm-light",
            Theme::CharmDark => "charm-dark",
        };
        format!(
            "# ArkhPad preferences\ntheme={theme}\nzoom={}\nwrap={}\nline_numbers={}\nsyntax_enabled={}\ndisplay_backend={}\n",
            self.zoom,
            self.wrap,
            self.line_numbers,
            self.syntax_enabled,
            self.display_backend.as_str(),
        )
    }

    pub fn load(path: &Path) -> io::Result<Self> {
        match fs::read_to_string(path) {
            Ok(text) => Ok(Self::parse(&text)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error),
        }
    }

    pub fn save(self, path: &Path) -> io::Result<()> {
        let parent = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .ok_or_else(|| io::Error::other("Invalid preferences path"))?;
        fs::create_dir_all(parent)?;
        // Create a unique sibling file; never truncate the existing preferences.
        for attempt in 0..100 {
            let temporary =
                parent.join(format!(".preferences-{}-{attempt}.tmp", std::process::id()));
            let mut file = match fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&temporary)
            {
                Ok(file) => file,
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error),
            };
            let written = file
                .write_all(self.encode().as_bytes())
                .and_then(|()| file.sync_all());
            drop(file);
            let result = written.and_then(|()| fs::rename(&temporary, path));
            if result.is_err() {
                let _ = fs::remove_file(&temporary);
            }
            return result;
        }
        Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "No temporary preferences filename available",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn syntax_preference_round_trip_and_legacy_defaults() {
        assert!(Preferences::parse("zoom=150").syntax_enabled);
        assert!(Preferences::parse("syntax_enabled=invalid").syntax_enabled);
        let preferences = Preferences {
            syntax_enabled: false,
            ..Preferences::default()
        };
        assert_eq!(Preferences::parse(&preferences.encode()), preferences);
    }

    #[test]
    fn all_themes_round_trip() {
        for theme in Theme::ALL {
            let preferences = Preferences {
                theme,
                zoom: 150,
                wrap: false,
                line_numbers: true,
                ..Preferences::default()
            };
            assert_eq!(Preferences::parse(&preferences.encode()), preferences);
        }
    }

    #[test]
    fn display_backend_round_trip_and_legacy_defaults() {
        for backend in [
            DisplayBackend::Auto,
            DisplayBackend::Wayland,
            DisplayBackend::X11,
        ] {
            let preferences = Preferences {
                display_backend: backend,
                ..Preferences::default()
            };
            assert_eq!(Preferences::parse(&preferences.encode()), preferences);
        }
        assert_eq!(
            Preferences::parse("zoom=150").display_backend,
            DisplayBackend::Auto
        );
        assert_eq!(
            Preferences::parse("display_backend=unknown").display_backend,
            DisplayBackend::Auto
        );
    }

    #[test]
    fn invalid_values_keep_defaults_and_valid_fields_survive() {
        let preferences = Preferences::parse(
            "theme=unknown\nzoom=999\nwrap=false\nline_numbers=invalid\nother=ignored\n",
        );
        assert_eq!(
            preferences,
            Preferences {
                wrap: false,
                ..Preferences::default()
            }
        );
        assert_eq!(Preferences::parse("zoom=55").zoom, 100);
        assert_eq!(Preferences::parse("zoom=50").zoom, 50);
        assert_eq!(Preferences::parse("zoom=300").zoom, 300);
    }

    #[test]
    fn missing_file_and_repeated_saves() -> io::Result<()> {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(io::Error::other)?
            .as_nanos();
        let dir = env::temp_dir().join(format!("arkhpad-test-{}-{unique}", std::process::id()));
        fs::create_dir(&dir)?;
        let path = dir.join("nested").join("preferences.conf");
        let result = (|| -> io::Result<()> {
            assert_eq!(Preferences::load(&path)?, Preferences::default());
            let first = Preferences {
                theme: Theme::CharmDark,
                ..Preferences::default()
            };
            first.save(&path)?;
            assert_eq!(Preferences::load(&path)?, first);
            let second = Preferences { zoom: 200, ..first };
            second.save(&path)?;
            assert_eq!(Preferences::load(&path)?, second);
            assert_eq!(fs::read_dir(path.parent().unwrap())?.count(), 1);
            Ok(())
        })();
        let cleanup = fs::remove_dir_all(dir);
        result.and(cleanup)
    }
}

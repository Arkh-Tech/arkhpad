//! Linux display selection before the GUI and the single-instance lock.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DisplayBackend {
    #[default]
    Auto,
    Wayland,
    X11,
}

impl DisplayBackend {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "auto" => Some(Self::Auto),
            "wayland" => Some(Self::Wayland),
            "x11" => Some(Self::X11),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Wayland => "wayland",
            Self::X11 => "x11",
        }
    }

    #[cfg(any(target_os = "linux", test))]
    fn needs_x11_environment(self, has_x11: bool, has_wayland: bool) -> bool {
        self != Self::Wayland && has_x11 && has_wayland
    }
}

#[cfg(target_os = "linux")]
pub fn prepare() -> std::io::Result<()> {
    use crate::services::preferences::{self, Preferences};
    use std::{env, os::unix::process::CommandExt, process::Command};

    let preferences = match preferences::config_path() {
        Some(path) => Preferences::load(&path).unwrap_or_else(|error| {
            eprintln!("ArkhPad: erro ao ler preferências gráficas: {error}");
            Preferences::default()
        }),
        None => Preferences::default(),
    };
    let has_x11 = env::var_os("DISPLAY").is_some_and(|value| !value.is_empty());
    // Even empty Wayland variables must be removed before restarting to X11.
    let has_wayland =
        env::var_os("WAYLAND_DISPLAY").is_some() || env::var_os("WAYLAND_SOCKET").is_some();
    let switch_to_x11 = preferences
        .display_backend
        .needs_x11_environment(has_x11, has_wayland);
    if !has_x11 || (has_wayland && !switch_to_x11) {
        return Ok(());
    }
    let cursor = match super::cursor_theme::compatibility_environment() {
        Ok(cursor) => cursor,
        Err(error) => {
            eprintln!("ArkhPad: não foi possível ajustar o cursor X11: {error}");
            None
        }
    };
    if !switch_to_x11 && cursor.is_none() {
        return Ok(());
    }
    // Replace this process before the GUI and instance lock exist.
    // On the next invocation the Wayland variables are absent and any
    // generated cursor alias is already on the search path.
    let mut command = Command::new(env::current_exe()?);
    command.args(env::args_os().skip(1));
    if switch_to_x11 {
        command
            .env_remove("WAYLAND_DISPLAY")
            .env_remove("WAYLAND_SOCKET");
    }
    if let Some((theme, path)) = cursor {
        command
            .env("XCURSOR_THEME", theme)
            .env("XCURSOR_PATH", path);
    }
    Err(command.exec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn x11_compatibility_requires_both_environments() {
        for backend in [DisplayBackend::Auto, DisplayBackend::X11] {
            assert!(backend.needs_x11_environment(true, true));
            assert!(!backend.needs_x11_environment(true, false));
            assert!(!backend.needs_x11_environment(false, true));
            assert!(!backend.needs_x11_environment(false, false));
        }
        for x11 in [false, true] {
            for wayland in [false, true] {
                assert!(!DisplayBackend::Wayland.needs_x11_environment(x11, wayland));
            }
        }
    }
}

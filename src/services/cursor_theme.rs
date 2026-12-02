//! Supply a missing default cursor alias without changing the installed theme.

use std::{
    collections::hash_map::DefaultHasher,
    env,
    ffi::{OsStr, OsString},
    fs,
    hash::{Hash, Hasher},
    io,
    os::unix::fs::symlink,
    path::{Component, Path, PathBuf},
    process::Command,
};

fn absolute_env(key: &str) -> Option<PathBuf> {
    env::var_os(key)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
}

fn resource_theme(resources: &str) -> Option<&str> {
    resources.lines().find_map(|line| {
        let (key, value) = line.split_once(':')?;
        let value = value.trim();
        (key.trim() == "Xcursor.theme" && !value.is_empty()).then_some(value)
    })
}

fn selected_theme() -> Option<OsString> {
    if let Some(theme) = env::var_os("XCURSOR_THEME") {
        return Some(theme);
    }
    let output = Command::new("xrdb").arg("-query").output().ok()?;
    if !output.status.success() {
        return None;
    }
    resource_theme(std::str::from_utf8(&output.stdout).ok()?).map(OsString::from)
}

fn search_paths() -> Vec<PathBuf> {
    if let Some(value) = env::var_os("XCURSOR_PATH") {
        return env::split_paths(&value).collect();
    }
    let mut roots = Vec::new();
    if let Some(home) = absolute_env("HOME") {
        roots.push(home.join(".local/share/icons"));
        roots.push(home.join(".icons"));
    }
    roots.extend([
        PathBuf::from("/usr/share/icons"),
        PathBuf::from("/usr/share/pixmaps"),
    ]);
    roots
}

fn expand_root(root: &Path, home: Option<&Path>) -> Option<PathBuf> {
    if root.as_os_str().is_empty() {
        return None;
    }
    if let Ok(rest) = root.strip_prefix("~") {
        return home.map(|path| path.join(rest));
    }
    Some(root.to_path_buf())
}

fn missing_alias(theme: &OsStr, roots: &[PathBuf], home: Option<&Path>) -> Option<PathBuf> {
    // A theme must be a single directory name, never an arbitrary path.
    let mut components = Path::new(theme).components();
    if !matches!(components.next(), Some(Component::Normal(name)) if name == theme)
        || components.next().is_some()
        || theme.as_encoded_bytes().contains(&b':')
    {
        return None;
    }
    let dirs: Vec<_> = roots
        .iter()
        .filter_map(|root| expand_root(root, home))
        .map(|root| root.join(theme).join("cursors"))
        .collect();
    if dirs.iter().any(|dir| dir.join("default").is_file()) {
        return None;
    }
    dirs.iter()
        .map(|dir| dir.join("left_ptr"))
        .find(|file| file.is_file())
}

fn overlay_path(cache: &Path, theme: &OsStr, source: &Path) -> io::Result<PathBuf> {
    let source = source.canonicalize()?;
    let mut hash = DefaultHasher::new();
    source.hash(&mut hash);
    let root = cache
        .join("arkhpad/cursor-compat-v1")
        .join(format!("{:016x}", hash.finish()));
    let dir = root.join(theme).join("cursors");
    fs::create_dir_all(&dir)?;
    let alias = dir.join("default");
    // Concurrent starts may create the same link. Never replace existing files.
    match symlink(&source, &alias) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            if fs::read_link(&alias)? != source {
                return Err(error);
            }
        }
        Err(error) => return Err(error),
    }
    Ok(root)
}

/// Return a process-local theme and search path only when an alias is needed.
/// The next invocation sees the existing alias and returns None.
pub(super) fn compatibility_environment() -> io::Result<Option<(OsString, OsString)>> {
    let Some(theme) = selected_theme() else {
        return Ok(None);
    };
    let home = absolute_env("HOME");
    let roots = search_paths();
    let Some(source) = missing_alias(&theme, &roots, home.as_deref()) else {
        return Ok(None);
    };
    let Some(cache) =
        absolute_env("XDG_CACHE_HOME").or_else(|| home.map(|path| path.join(".cache")))
    else {
        return Ok(None);
    };
    let overlay = overlay_path(&cache, &theme, &source)?;
    let path = env::join_paths(std::iter::once(overlay).chain(roots)).map_err(io::Error::other)?;
    Ok(Some((theme, path)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_xcursor_resource_without_changing_size() {
        assert_eq!(
            resource_theme("Xcursor.size:\t24\nXcursor.theme:\tOxygen_White\n"),
            Some("Oxygen_White")
        );
        assert_eq!(resource_theme("Xcursor.size: 24\nXcursor.theme: \n"), None);
    }

    #[test]
    fn missing_default_alias_preserves_original_and_stops_reexec() -> io::Result<()> {
        let root = env::temp_dir().join(format!("arkhpad-cursor-test-{}", std::process::id()));
        fs::create_dir(&root)?;
        let result = (|| -> io::Result<()> {
            let icons = root.join("icons");
            let theme = OsStr::new("Example");
            let dir = icons.join(theme).join("cursors");
            fs::create_dir_all(&dir)?;
            let source = dir.join("left_ptr");
            fs::write(&source, b"test cursor")?;
            let roots = [icons.clone()];
            assert_eq!(missing_alias(theme, &roots, None), Some(source.clone()));
            assert!(missing_alias(OsStr::new("../Example"), &roots, None).is_none());
            let overlay = overlay_path(&root, theme, &source)?;
            assert_eq!(overlay_path(&root, theme, &source)?, overlay);
            assert_eq!(
                fs::read(overlay.join(theme).join("cursors/default"))?,
                b"test cursor"
            );
            assert!(!dir.join("default").exists());
            assert!(missing_alias(theme, &[overlay, icons.clone()], None).is_none());
            fs::write(dir.join("default"), b"original")?;
            assert!(missing_alias(theme, &roots, None).is_none());
            assert_eq!(fs::read(dir.join("default"))?, b"original");
            Ok(())
        })();
        let cleanup = fs::remove_dir_all(root);
        result.and(cleanup)
    }
}

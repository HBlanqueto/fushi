use std::path::{Path, PathBuf};

/// The `XDG_*_DIR` entries of a `user-dirs.dirs` file, as (`DESKTOP`, path); a folder set to `$HOME` is disabled and left out.
pub fn user_dirs(contents: &str, home: &Path) -> Vec<(String, PathBuf)> {
    contents
        .lines()
        .filter_map(|line| {
            let (key, value) = line.trim().split_once('=')?;
            let name = key.strip_prefix("XDG_")?.strip_suffix("_DIR")?;
            let value = value.strip_prefix('"')?.strip_suffix('"')?;
            let path = match value.strip_prefix("$HOME") {
                Some(rest) => home.join(rest.trim_start_matches('/')),
                None if value.starts_with('/') => PathBuf::from(value),
                None => return None,
            };
            (path != home).then(|| (name.to_owned(), path))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_home_relative_and_absolute_dirs_and_skips_disabled_ones() {
        let file = "# comment\nXDG_DESKTOP_DIR=\"$HOME/Desktop\"\nXDG_MUSIC_DIR=\"/srv/music\"\nXDG_TEMPLATES_DIR=\"$HOME/\"\nXDG_VIDEOS_DIR=relative\n";
        let dirs = user_dirs(file, Path::new("/home/ana"));
        assert_eq!(
            dirs,
            vec![
                ("DESKTOP".to_owned(), PathBuf::from("/home/ana/Desktop")),
                ("MUSIC".to_owned(), PathBuf::from("/srv/music")),
            ]
        );
    }
}

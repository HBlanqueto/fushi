//! GTK's bookmarks file, the sidebar's user favorites (docs/linux-integration.md §1): one URI per line, then an
//! optional space and label. There is no spec; GTK 3 and 4, Nautilus, Thunar and the GTK file chooser read it.

use std::path::PathBuf;

/// The local folders and files the file lists, in its order.
pub fn parse(contents: &str) -> Vec<PathBuf> {
    contents
        .lines()
        .filter_map(|line| bk::portal::file_path(uri(line)))
        .collect()
}

/// `contents` with its local entries replaced by `paths`, in that order; a kept entry keeps its label, and other URIs
/// (sftp, smb) stay after them.
pub fn write(contents: &str, paths: &[PathBuf]) -> String {
    let lines: Vec<&str> = contents
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();
    let local = paths.iter().map(|path| {
        let uri = bk::portal::file_uri(path);
        lines
            .iter()
            .find(|line| self::uri(line) == uri)
            .map_or(uri, |line| (*line).to_owned())
    });
    let remote = lines
        .iter()
        .filter(|line| bk::portal::file_path(uri(line)).is_none())
        .map(|line| (*line).to_owned());
    local.chain(remote).map(|line| line + "\n").collect()
}

fn uri(line: &str) -> &str {
    line.split_once(' ').map_or(line, |(uri, _)| uri)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bookmarks_keep_labels_and_remote_entries_when_rewritten() {
        let file =
            "file:///home/ana/Proyectos Trabajo\nsftp://server/srv\nfile:///home/ana/M%C3%BAsica\n";
        assert_eq!(
            parse(file),
            [
                PathBuf::from("/home/ana/Proyectos"),
                PathBuf::from("/home/ana/Música")
            ]
        );
        let written = write(
            file,
            &[
                PathBuf::from("/home/ana/Música"),
                PathBuf::from("/home/ana/Proyectos"),
                PathBuf::from("/tmp/a b"),
            ],
        );
        assert_eq!(
            written,
            "file:///home/ana/M%C3%BAsica\nfile:///home/ana/Proyectos Trabajo\nfile:///tmp/a%20b\nsftp://server/srv\n"
        );
        assert_eq!(write("", &[]), "");
    }
}

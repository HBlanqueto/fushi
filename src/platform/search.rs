//! Search by name without an index: the walk of docs/linux-integration.md section 9 (v1), and the rows LocalSearch
//! writes when an index answers first.

use std::collections::VecDeque;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// How often a walk hands over what it found.
const BATCH: Duration = Duration::from_millis(100);

/// The entries under `scope` whose names contain `query` (case-insensitively), shallow ones first. The walk skips
/// hidden entries, follows no links and stays on `scope`'s device; it stops between folders once `cancelled` holds.
pub fn walk(
    query: &str,
    scope: &Path,
    cancelled: &AtomicBool,
    mut found: impl FnMut(Vec<PathBuf>),
) {
    let query = query.to_lowercase();
    let Ok(device) = scope.metadata().map(|metadata| metadata.dev()) else {
        return;
    };
    let mut folders = VecDeque::from([scope.to_path_buf()]);
    let (mut batch, mut since) = (Vec::new(), Instant::now());
    while let Some(folder) = folders.pop_front() {
        if cancelled.load(Ordering::Relaxed) {
            return;
        }
        for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().to_lowercase();
            if name.starts_with('.') {
                continue;
            }
            if name.contains(&query) {
                batch.push(entry.path());
            }
            let on_device = entry
                .metadata()
                .is_ok_and(|metadata| metadata.dev() == device);
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) && on_device {
                folders.push_back(entry.path());
            }
        }
        if !batch.is_empty() && since.elapsed() >= BATCH {
            found(std::mem::take(&mut batch));
            since = Instant::now();
        }
    }
    if !batch.is_empty() {
        found(batch);
    }
}

/// The typed text as full-text terms LocalSearch's `fts:match` takes: each run of letters and digits becomes a
/// prefix term (`report*`), so FTS operators, quotes and punctuation in the text cannot change the match. None when
/// the text has no word.
pub fn fts_terms(query: &str) -> Option<String> {
    let terms: Vec<String> = query
        .split(|char: char| !char.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(|word| format!("{}*", word.to_lowercase()))
        .collect();
    (!terms.is_empty()).then(|| terms.join(" "))
}

/// The first column of each row of a TinySPARQL cursor stream, as `org.freedesktop.Tracker3.Endpoint.Query` writes it:
/// per row an `i32` column count, the columns' types, each column's end offset, then the NUL-ended strings, all in
/// host byte order (tinysparql `tracker-endpoint-dbus.c`).
pub fn cursor_rows(bytes: &[u8]) -> Vec<String> {
    let int = |at: usize| Some(i32::from_ne_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
    let mut rows = Vec::new();
    let mut at = 0;
    while let Some(columns) = int(at)
        .and_then(|count| usize::try_from(count).ok())
        .filter(|&count| count > 0)
    {
        let offsets = at + 4 + 4 * columns;
        let strings = offsets + 4 * columns;
        let (Some(first_end), Some(last_end)) = (int(offsets), int(offsets + 4 * (columns - 1)))
        else {
            break;
        };
        let (Ok(first_end), Ok(last_end)) = (usize::try_from(first_end), usize::try_from(last_end))
        else {
            break;
        };
        let Some(first) = bytes.get(strings..strings + first_end) else {
            break;
        };
        rows.push(String::from_utf8_lossy(first).into_owned());
        at = strings + last_end + 1;
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn walk_matches_names_shallow_first_and_skips_hidden_entries() {
        let root = std::env::temp_dir().join(format!("fushi-search-{}", std::process::id()));
        for path in [
            "Notes/old notes.txt",
            "notes.md",
            ".hidden/notes",
            "Photos/a.png",
        ] {
            let path = root.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "").unwrap();
        }
        let mut results = Vec::new();
        walk("NOTES", &root, &AtomicBool::new(false), |batch| {
            results.extend(batch)
        });
        let names: Vec<_> = results
            .iter()
            .map(|path| path.strip_prefix(&root).unwrap().to_owned())
            .collect();
        assert_eq!(names.len(), 3);
        assert_eq!(names.last(), Some(&PathBuf::from("Notes/old notes.txt")));
        assert!(
            names.contains(&PathBuf::from("Notes")) && names.contains(&PathBuf::from("notes.md"))
        );
        let mut nothing = Vec::new();
        walk("notes", &root, &AtomicBool::new(true), |batch| {
            nothing.extend(batch)
        });
        assert!(nothing.is_empty());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn fts_terms_keeps_only_words_as_prefix_terms() {
        assert_eq!(
            fts_terms("Tax report-2024!").as_deref(),
            Some("tax* report* 2024*")
        );
        assert_eq!(
            fts_terms("\"x\" OR NEAR(y)").as_deref(),
            Some("x* or* near* y*")
        );
        assert_eq!(fts_terms("año").as_deref(), Some("año*"));
        assert_eq!(fts_terms(" -* "), None);
    }

    #[test]
    fn cursor_rows_reads_the_first_column_of_each_row() {
        let mut stream = Vec::new();
        for row in [["file:///a", "x"], ["file:///b%20c", ""]] {
            stream.extend(2i32.to_ne_bytes());
            stream.extend([0i32, 0].iter().flat_map(|kind| kind.to_ne_bytes()));
            let first = row[0].len() as i32;
            stream.extend(first.to_ne_bytes());
            stream.extend((first + 1 + row[1].len() as i32).to_ne_bytes());
            for value in row {
                stream.extend(value.as_bytes());
                stream.push(0);
            }
        }
        assert_eq!(cursor_rows(&stream), ["file:///a", "file:///b%20c"]);
        assert_eq!(cursor_rows(&stream[..10]), Vec::<String>::new());
    }
}

//! Serves `org.freedesktop.FileManager1`, so "Show in Folder" in other apps and the OpenURI portal's
//! `OpenDirectory` open Fushi. https://wiki.freedesktop.org/Specifications/file-manager-interface/

use std::path::PathBuf;
use std::sync::OnceLock;

use zbus::fdo;

use crate::platform::{Show, ShowRequest};

struct FileManager(Box<dyn Fn(ShowRequest) + Send + Sync>);

/// The paths of the `file://` URIs; any other scheme (or a remote host) cannot be shown.
fn paths(uris: &[String]) -> Vec<PathBuf> {
    uris.iter()
        .filter_map(|uri| bk::portal::file_path(uri))
        .collect()
}

impl FileManager {
    fn request(&self, show: Show, uris: Vec<String>, startup_id: String) -> fdo::Result<()> {
        let paths = paths(&uris);
        if paths.is_empty() {
            return Err(fdo::Error::InvalidArgs("no file:// URI to show".to_owned()));
        }
        (self.0)(ShowRequest {
            show,
            paths,
            startup_id,
        });
        Ok(())
    }
}

#[zbus::interface(name = "org.freedesktop.FileManager1")]
impl FileManager {
    fn show_folders(&self, uris: Vec<String>, startup_id: String) -> fdo::Result<()> {
        self.request(Show::Folders, uris, startup_id)
    }

    fn show_items(&self, uris: Vec<String>, startup_id: String) -> fdo::Result<()> {
        self.request(Show::Items, uris, startup_id)
    }

    fn show_item_properties(&self, uris: Vec<String>, startup_id: String) -> fdo::Result<()> {
        self.request(Show::ItemProperties, uris, startup_id)
    }
}

// The connection runs its own executor thread; keeping it here keeps the name for the life of the process.
static SERVER: OnceLock<zbus::blocking::Connection> = OnceLock::new();

pub fn serve(on_request: impl Fn(ShowRequest) + Send + Sync + 'static) -> zbus::Result<()> {
    if SERVER.get().is_some() {
        return Ok(());
    }
    let connection = zbus::blocking::connection::Builder::session()?
        .serve_at(
            "/org/freedesktop/FileManager1",
            FileManager(Box::new(on_request)),
        )?
        .name("org.freedesktop.FileManager1")?
        .build()?;
    let _ = SERVER.set(connection);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_local_file_uris_become_paths() {
        let uris = ["file:///tmp/a%20b", "http://example.org/a", "file://host/a"].map(String::from);
        assert_eq!(paths(&uris), [PathBuf::from("/tmp/a b")]);
        assert!(paths(&uris[1..]).is_empty());
    }
}

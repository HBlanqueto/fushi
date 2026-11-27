//! Serves `org.freedesktop.FileManager1`, so "Show in Folder" in other apps and the OpenURI portal's
//! `OpenDirectory` open Fushi. https://wiki.freedesktop.org/Specifications/file-manager-interface/

use std::sync::OnceLock;

use crate::platform::{Show, ShowRequest};

struct FileManager(Box<dyn Fn(ShowRequest) + Send + Sync>);

impl FileManager {
    fn request(&self, show: Show, uris: Vec<String>, startup_id: String) {
        let paths = uris
            .iter()
            .filter_map(|uri| bk::portal::file_path(uri))
            .collect();
        (self.0)(ShowRequest {
            show,
            paths,
            startup_id,
        });
    }
}

#[zbus::interface(name = "org.freedesktop.FileManager1")]
impl FileManager {
    fn show_folders(&self, uris: Vec<String>, startup_id: String) {
        self.request(Show::Folders, uris, startup_id);
    }

    fn show_items(&self, uris: Vec<String>, startup_id: String) {
        self.request(Show::Items, uris, startup_id);
    }

    fn show_item_properties(&self, uris: Vec<String>, startup_id: String) {
        self.request(Show::ItemProperties, uris, startup_id);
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

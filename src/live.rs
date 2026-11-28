//! Live updates: Finder shows at once what other apps change in the folders on screen.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use bk::app::{Publisher, use_published};
use bk::prelude::*;

use crate::platform::{self, Volume, Watcher};

/// A count that goes up each time one of `folders` changes, a burst at a time; the watch follows `folders`.
pub fn use_folder_changes(folders: Vec<PathBuf>) -> State<u64> {
    let publisher = use_hook(|| Rc::new(RefCell::new(None::<Arc<Publisher<u64>>>)));
    let slot = publisher.clone();
    let changes = use_published(0, move |sender| *slot.borrow_mut() = Some(Arc::new(sender)));
    let count = use_hook(|| Arc::new(AtomicU64::new(0)));
    let watching = use_hook(|| Rc::new(RefCell::new((Vec::new(), None::<Watcher>))));
    if watching.borrow().0 != folders {
        let (sender, count) = (publisher.borrow().clone(), count.clone());
        let watcher = platform::watch(folders.clone(), move |_| {
            if let Some(sender) = &sender {
                sender.send(count.fetch_add(1, Ordering::Relaxed) + 1);
            }
        });
        *watching.borrow_mut() = (folders, watcher.ok());
    }
    changes
}

/// The volumes, kept current by `platform::watch_volumes` while the component lives: a disk that comes or goes shows.
pub fn use_volumes() -> State<Vec<Volume>> {
    let watcher = use_hook(|| Rc::new(RefCell::new(None::<Watcher>)));
    let slot = watcher.clone();
    use_published(Vec::new(), move |publisher| {
        *slot.borrow_mut() = platform::watch_volumes(move |volumes| publisher.send(volumes)).ok();
    })
}

/// The ejectable volume that holds `folder`: what File ▸ Eject ejects for a window.
pub fn volume_of(volumes: &[Volume], folder: &Path) -> Option<Volume> {
    volumes
        .iter()
        .filter(|volume| volume.ejectable)
        .find(|volume| {
            volume
                .path
                .as_ref()
                .is_some_and(|root| folder.starts_with(root))
        })
        .cloned()
}

/// What `platform::search` finds for `query` under `scope`, growing as it is found; empty for an empty query. A new
/// query or scope starts it again.
pub fn use_search(query: String, scope: PathBuf) -> State<Vec<PathBuf>> {
    let publisher = use_hook(|| Rc::new(RefCell::new(None::<Arc<Publisher<Vec<PathBuf>>>>)));
    let slot = publisher.clone();
    let found = use_published(Vec::new(), move |sender| {
        *slot.borrow_mut() = Some(Arc::new(sender))
    });
    let generation = use_hook(|| Arc::new(AtomicU64::new(0)));
    let searching = use_hook(|| {
        Rc::new(RefCell::new((
            (String::new(), PathBuf::new()),
            None::<platform::Search>,
        )))
    });
    if searching.borrow().0 != (query.clone(), scope.clone()) {
        // A batch from a search the user typed past must not land over the new one's.
        let current = generation.fetch_add(1, Ordering::Relaxed) + 1;
        let sender = publisher.borrow().clone();
        if let Some(sender) = &sender {
            sender.send(Vec::new());
        }
        let (generation, results) = (generation.clone(), Mutex::new(Vec::new()));
        let search = (!query.is_empty()).then(|| {
            platform::search(query.clone(), scope.clone(), move |batch, _ended| {
                if let (Some(sender), Ok(mut all)) = (&sender, results.lock())
                    && generation.load(Ordering::Relaxed) == current
                {
                    all.extend(batch);
                    sender.send(all.clone());
                }
            })
        });
        *searching.borrow_mut() = ((query, scope), search);
    }
    found
}

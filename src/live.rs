//! Live updates: Finder shows at once what other apps change in the folders on screen.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use bk::app::{Publisher, use_published};
use bk::prelude::*;

use crate::platform::{self, Watcher};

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

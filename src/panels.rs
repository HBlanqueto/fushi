use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashMap};

use bk::app::{Publisher, use_published};
use bk::prelude::*;

// The single windows open now (the inspector, the progress window); browser windows watch the set for the
// Show/Hide titles of their menu items.
thread_local! {
    static OPEN: RefCell<BTreeSet<&'static str>> = const { RefCell::new(BTreeSet::new()) };
    static WATCHERS: RefCell<HashMap<u64, Publisher<BTreeSet<&'static str>>>> = RefCell::new(HashMap::new());
    static NEXT_WATCHER: Cell<u64> = const { Cell::new(0) };
}

pub fn is_open(id: &str) -> bool {
    OPEN.with(|open| open.borrow().contains(id))
}

/// The single windows open now, kept current in a browser window.
pub fn use_open_panels() -> State<BTreeSet<&'static str>> {
    let key = use_hook(|| NEXT_WATCHER.replace(NEXT_WATCHER.get() + 1));
    let open = use_published(OPEN.with(|open| open.borrow().clone()), move |publisher| {
        WATCHERS.with(|watchers| watchers.borrow_mut().insert(key, publisher));
    });
    use_drop(move || {
        WATCHERS.with(|watchers| watchers.borrow_mut().remove(&key));
    });
    open
}

/// Marks the window `id` open while the calling component lives.
pub fn use_panel(id: &'static str) {
    use_hook(|| mark(id, true));
    use_drop(move || mark(id, false));
}

fn mark(id: &'static str, open: bool) {
    let now = OPEN.with(|set| {
        let mut set = set.borrow_mut();
        match open {
            true => set.insert(id),
            false => set.remove(id),
        };
        set.clone()
    });
    WATCHERS.with(|watchers| {
        watchers
            .borrow()
            .values()
            .for_each(|publisher| publisher.send(now.clone()))
    });
}

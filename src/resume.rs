//! Finder's resumable copies: «Conservar copia reanudable» keeps a stopped copy's partial item and its plan, and
//! «Reanudar copia» on that item finishes the copy.

use std::io;
use std::path::{Path, PathBuf};

use bk::app::{load_defaults, set_default};
use serde::{Deserialize, Serialize};

use crate::ID;

const KEY: &str = "resumable_copies";

/// A stopped copy kept to finish later: its partial item, the folder it goes to, and the sources still to go, the
/// interrupted one first.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Resumable {
    pub partial: PathBuf,
    pub folder: PathBuf,
    pub left: Vec<PathBuf>,
}

#[derive(Default, Deserialize)]
struct Stored {
    #[serde(default)]
    resumable_copies: Vec<Resumable>,
}

fn kept() -> Vec<Resumable> {
    load_defaults::<Stored>(ID).resumable_copies
}

pub fn keep(copy: Resumable) -> io::Result<()> {
    let mut copies = kept();
    copies.retain(|kept| kept.partial != copy.partial);
    copies.push(copy);
    set_default(ID, KEY, &copies)
}

pub fn is_kept(partial: &Path) -> bool {
    kept().iter().any(|copy| copy.partial == partial)
}

/// Takes the kept copy whose partial item is `partial` out of the defaults.
pub fn take(partial: &Path) -> Option<Resumable> {
    let mut copies = kept();
    let index = copies.iter().position(|copy| copy.partial == partial)?;
    let copy = copies.remove(index);
    set_default(ID, KEY, &copies).ok()?;
    Some(copy)
}

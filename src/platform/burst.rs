//! Folder events gathered into bursts, so a listing refreshes once for a copy of many files.

use std::path::PathBuf;
use std::time::{Duration, Instant};

/// How long a burst gathers after its first event (docs/linux-integration.md, section 7: about 100 ms).
pub const GATHER: Duration = Duration::from_millis(100);

#[derive(Default)]
pub struct Burst {
    folders: Vec<PathBuf>,
    since: Option<Instant>,
}

impl Burst {
    pub fn add(&mut self, folder: PathBuf, now: Instant) {
        if !self.folders.contains(&folder) {
            self.folders.push(folder);
        }
        self.since.get_or_insert(now);
    }

    /// How long until the burst is due; None while nothing changed.
    pub fn wait(&self, now: Instant) -> Option<Duration> {
        self.since
            .map(|since| GATHER.saturating_sub(now.saturating_duration_since(since)))
    }

    /// The burst's folders, each once, when it is due.
    pub fn take_due(&mut self, now: Instant) -> Option<Vec<PathBuf>> {
        (self.wait(now)? == Duration::ZERO).then(|| {
            self.since = None;
            std::mem::take(&mut self.folders)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_burst_gathers_each_folder_once_from_its_first_event() {
        let start = Instant::now();
        let mut burst = Burst::default();
        assert_eq!(burst.wait(start), None);
        burst.add("/a".into(), start);
        burst.add("/b".into(), start + Duration::from_millis(60));
        burst.add("/a".into(), start + Duration::from_millis(90));
        assert_eq!(
            burst.wait(start + Duration::from_millis(60)),
            Some(Duration::from_millis(40))
        );
        assert_eq!(burst.take_due(start + Duration::from_millis(99)), None);
        let due = burst.take_due(start + GATHER).unwrap();
        assert_eq!(due, [PathBuf::from("/a"), PathBuf::from("/b")]);
        assert_eq!(burst.wait(start + GATHER), None);
        burst.add("/c".into(), start + Duration::from_millis(500));
        assert_eq!(burst.wait(start + Duration::from_millis(500)), Some(GATHER));
    }
}

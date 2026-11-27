use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use bk::app::use_menu_action;
use bk::main_menu::{use_menu_enabled, use_menu_label};
use bk::platform::WindowControls;
use bk::prelude::*;
use torin::prelude::Gaps;

use crate::localize::tr;
use crate::menus::SHOW_PROGRESS_WINDOW;
use crate::{format, panels};

pub const PROGRESS_ID: &str = "progress";
/// Finder opens its progress window for an operation that is still running after this long.
pub const SHOWN_AFTER: Duration = Duration::from_secs(1);

/// The value of the progress window: one window lists every operation under way, as Finder's.
#[derive(Clone, PartialEq)]
pub struct Progress;

/// One operation under way on a thread: its title, bytes done of the total, and whether Stop was pressed.
pub struct Job {
    title: String,
    started: Instant,
    done: AtomicU64,
    total: AtomicU64,
    stopped: AtomicBool,
}

static JOBS: Mutex<Vec<Arc<Job>>> = Mutex::new(Vec::new());

fn jobs() -> std::sync::MutexGuard<'static, Vec<Arc<Job>>> {
    JOBS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Lists a new operation; it stays listed until `end`.
pub fn start(title: String) -> Arc<Job> {
    let job = Arc::new(Job {
        title,
        started: Instant::now(),
        done: AtomicU64::new(0),
        total: AtomicU64::new(0),
        stopped: AtomicBool::new(false),
    });
    jobs().push(job.clone());
    job
}

pub fn end(job: &Arc<Job>) {
    jobs().retain(|listed| !Arc::ptr_eq(listed, job));
}

pub fn listed(job: &Arc<Job>) -> bool {
    jobs().iter().any(|listed| Arc::ptr_eq(listed, job))
}

impl Job {
    pub fn set_total(&self, bytes: u64) {
        self.total.store(bytes, Ordering::Relaxed);
    }

    /// Counts `bytes` done; false once Stop was pressed, so the work ends there.
    pub fn advance(&self, bytes: u64) -> bool {
        self.done.fetch_add(bytes, Ordering::Relaxed);
        !self.stopped.load(Ordering::Relaxed)
    }

    pub fn stopped(&self) -> bool {
        self.stopped.load(Ordering::Relaxed)
    }
}

/// Finder's line under the bar: "^0 of ^1 – ^2" (PW3), with the time left once there is enough to guess it.
pub fn status(done: u64, total: u64, elapsed: Duration) -> String {
    let (done, total, left) = (
        format::byte_count(done),
        format::byte_count(total),
        remaining(done, total, elapsed),
    );
    match left {
        Some(left) => tr!(
            "progress-status",
            done = done,
            total = total,
            left = time_left(left)
        ),
        None => tr!("progress-estimating", done = done, total = total),
    }
}

fn remaining(done: u64, total: u64, elapsed: Duration) -> Option<Duration> {
    if done == 0 || elapsed < Duration::from_secs(2) {
        return None;
    }
    let rate = done as f64 / elapsed.as_secs_f64();
    Some(Duration::from_secs_f64(
        total.saturating_sub(done) as f64 / rate,
    ))
}

/// Finder's rounded time left (U20–U26).
pub fn time_left(left: Duration) -> String {
    let seconds = left.as_secs();
    match seconds {
        0..=59 => tr!("about-seconds", count = seconds.max(1)),
        60..=89 => tr!("about-a-minute").to_owned(),
        90..=3299 => tr!("about-minutes", count = seconds.div_ceil(60)),
        3300..=5399 => tr!("about-an-hour").to_owned(),
        _ => tr!("about-hours", count = seconds.div_ceil(3600)),
    }
}

#[derive(PartialEq)]
pub struct ProgressWindow;

impl Component for ProgressWindow {
    fn render(&self) -> impl IntoElement {
        panels::use_panel(PROGRESS_ID);
        let listed = jobs().clone();
        let every = match listed.is_empty() {
            true => Duration::from_secs(1),
            false => Duration::from_millis(250),
        };
        use_timeline(true, every);
        let controls = WindowControls::get();
        use_hook(move || controls.set_title(tr!("progress-title")));
        let dismiss = use_dismiss_window();
        use_menu_enabled(SHOW_PROGRESS_WINDOW.id, true);
        use_menu_label(SHOW_PROGRESS_WINDOW.id, tr!("hide-progress-window"));
        use_menu_action(move |id| {
            if id == SHOW_PROGRESS_WINDOW.id {
                dismiss.dismiss();
            }
        });
        let rows = listed.into_iter().map(|job| {
            let (done, total) = (
                job.done.load(Ordering::Relaxed),
                job.total.load(Ordering::Relaxed),
            );
            // A job that cannot count its bytes (expanding an archive) shows a moving bar and no line.
            let bar = match total {
                0 => ProgressView::indeterminate(job.title.clone()),
                total => ProgressView::determinate(job.title.clone(), done as f32 / total as f32),
            };
            let line = match (job.stopped(), total) {
                (true, _) => tr!("stopping").to_owned(),
                (false, 0) => String::new(),
                (false, total) => status(done, total, job.started.elapsed()),
            };
            let stop = job.clone();
            VStack::new()
                .width(Size::fill())
                .cross_align(Alignment::Start)
                .spacing(4.0)
                .child(Text::new(job.title.clone()).line_limit(1))
                .child(
                    HStack::new()
                        .width(Size::fill())
                        .spacing(8.0)
                        .child(rect().width(Size::flex(1.0)).child(bar))
                        .child(
                            IconButton::new(Symbol::XMarkCircleFill, tr!("stop-button"))
                                .on_press(move |_| stop.stopped.store(true, Ordering::Relaxed)),
                        ),
                )
                .child(
                    Text::new(line)
                        .font(FOOTNOTE)
                        .foreground_style(ShapeStyle::Role(Role::SecondaryLabel)),
                )
                .into_element()
        });
        ScrollView::new().expanded().child(
            VStack::new()
                .width(Size::fill())
                .padding(Gaps::new_all(16.0))
                .spacing(16.0)
                .children(rows),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_left_waits_two_seconds_then_follows_the_rate() {
        assert_eq!(remaining(10, 100, Duration::from_secs(1)), None);
        assert_eq!(remaining(0, 100, Duration::from_secs(5)), None);
        assert_eq!(
            remaining(50, 100, Duration::from_secs(10)),
            Some(Duration::from_secs(10))
        );
    }

    #[test]
    fn a_stopped_job_asks_the_work_to_end() {
        let job = start("x".into());
        assert!(job.advance(5));
        job.stopped.store(true, Ordering::Relaxed);
        assert!(!job.advance(5));
        assert_eq!(job.done.load(Ordering::Relaxed), 10);
        end(&job);
    }
}

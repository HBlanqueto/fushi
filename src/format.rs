use std::time::{SystemTime, UNIX_EPOCH};

use bk::date::{CivilDate, CivilDateTime};

use crate::localize::tr;

/// The local date and time of `when` (POSIX `localtime_r`).
/// The local calendar fields of `when` (POSIX `localtime_r`).
pub fn local_tm(when: SystemTime) -> Option<libc::tm> {
    let seconds = match when.duration_since(UNIX_EPOCH) {
        Ok(after) => libc::time_t::try_from(after.as_secs()).ok()?,
        Err(before) => -libc::time_t::try_from(before.duration().as_secs()).ok()?,
    };
    let mut fields = std::mem::MaybeUninit::<libc::tm>::uninit();
    // SAFETY: both pointers are valid, and `fields` is read only after localtime_r filled it.
    unsafe {
        if libc::localtime_r(&seconds, fields.as_mut_ptr()).is_null() {
            return None;
        }
        Some(fields.assume_init())
    }
}

fn local(when: SystemTime) -> Option<CivilDateTime> {
    let fields = local_tm(when)?;
    Some(CivilDateTime::new(
        CivilDate::new(
            fields.tm_year + 1900,
            (fields.tm_mon + 1) as u32,
            fields.tm_mday as u32,
        ),
        fields.tm_hour as u32,
        fields.tm_min as u32,
    ))
}

/// Finder's Date Modified at its default column width: "Today at 9:30 AM", "Yesterday at …",
/// else "Mar 1, 2025 at 12:00 PM" (NSDateFormatter, medium date, short time, relative).
pub fn date_modified(when: SystemTime) -> String {
    date_text(when, true)
}

/// The same date always written out, as Get Info's General rows (docs/finder-behavior/get-info.md).
pub fn date_absolute(when: SystemTime) -> String {
    date_text(when, false)
}

fn date_text(when: SystemTime, relative: bool) -> String {
    let (Some(at), Some(now)) = (local(when), local(SystemTime::now())) else {
        return String::new();
    };
    let (hour, afternoon) = twelve_hour(at.hour);
    let time = if afternoon {
        tr!(
            "time-pm",
            hour = hour.to_string(),
            minute = format!("{:02}", at.minute)
        )
    } else {
        tr!(
            "time-am",
            hour = hour.to_string(),
            minute = format!("{:02}", at.minute)
        )
    };
    if relative && at.date == now.date {
        tr!("today-at", time = time)
    } else if relative && at.date == now.date.add_days(-1) {
        tr!("yesterday-at", time = time)
    } else {
        let absolute = tr!(
            "date-at",
            month = at.date.month,
            day = at.date.day.to_string(),
            year = at.date.year.to_string(),
            time = time.clone()
        );
        // es_MX's relative dates also name the day before yesterday ("antier"); en_US's do not.
        if relative && at.date == now.date.add_days(-2) {
            tr!("day-before-yesterday-at", time = time, date = absolute)
        } else {
            absolute
        }
    }
}

/// The 12-hour clock: the hour from 1 to 12, and whether it is after noon.
fn twelve_hour(hour: u32) -> (u32, bool) {
    ((hour + 11) % 12 + 1, hour >= 12)
}

/// A byte count as Finder writes it: decimal units, KB whole, MB with one decimal, GB and up with two.
pub fn byte_count(bytes: u64) -> String {
    const UNITS: [(&str, u64, usize); 4] = [
        ("TB", 1_000_000_000_000, 2),
        ("GB", 1_000_000_000, 2),
        ("MB", 1_000_000, 1),
        ("KB", 1_000, 0),
    ];
    match UNITS.iter().find(|(_, size, _)| bytes >= *size) {
        Some((unit, size, decimals)) => {
            format!("{:.*} {unit}", *decimals, bytes as f64 / *size as f64)
        }
        None => format!("{bytes} bytes"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn twelve_hour_turns_midnight_and_noon_into_twelve() {
        assert_eq!(twelve_hour(0), (12, false));
        assert_eq!(twelve_hour(9), (9, false));
        assert_eq!(twelve_hour(12), (12, true));
        assert_eq!(twelve_hour(23), (11, true));
    }

    #[test]
    fn local_reads_the_calendar_fields_of_a_time() {
        let at = local(UNIX_EPOCH + std::time::Duration::from_secs(86_400 * 400)).unwrap();
        assert_eq!((at.date.year, at.date.month), (1971, 2));
    }

    #[test]
    fn byte_count_uses_decimal_units_and_finder_precision() {
        assert_eq!(byte_count(512), "512 bytes");
        assert_eq!(byte_count(12_400), "12 KB");
        assert_eq!(byte_count(1_540_000), "1.5 MB");
        assert_eq!(byte_count(60_440_000_000), "60.44 GB");
    }
}

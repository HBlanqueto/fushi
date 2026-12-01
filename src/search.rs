//! A Finder search: the typed words and the Spotlight keywords that narrow them (`kind:`, `tag:`, `name:`, `date:`,
//! `modified:`, `created:`, docs/finder-behavior/feature-catalogue.md "Spotlight keywords"). Each platform turns it
//! into its index's query: Spotlight on macOS, LocalSearch (or the walk) on Linux.

use std::time::{SystemTime, UNIX_EPOCH};

/// What a search looks for: every word in the name or contents, and every criterion.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Query {
    pub words: Vec<String>,
    pub criteria: Vec<Criterion>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Criterion {
    Kind(Kind),
    /// A tag's name, matched without case.
    Tag(String),
    /// Text the name contains, without case.
    Name(String),
    /// A date field against a day, in days since 1970-01-01 (UTC).
    Date(DateField, Comparison, i64),
}

/// Finder's `kind:` values.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Application,
    Archive,
    Document,
    Folder,
    Image,
    Movie,
    Music,
    Pdf,
    Presentation,
    Text,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DateField {
    Modified,
    Created,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Comparison {
    Before,
    OnOrBefore,
    On,
    OnOrAfter,
    After,
}

/// The day `time` falls on, in days since 1970-01-01.
// shortcut: UTC days, not the local calendar; a search near midnight may take the next or last day. Use the local
// offset when date criteria get their own row.
pub fn day_of(time: SystemTime) -> i64 {
    match time.duration_since(UNIX_EPOCH) {
        Ok(since) => (since.as_secs() / 86_400) as i64,
        Err(before) => -((before.duration().as_secs() / 86_400) as i64) - 1,
    }
}

/// The typed text as a query. A keyword Fushi does not know, or a value it cannot read, stays a word, as Spotlight
/// searches for text it does not parse. `today` reads `date:today` and `date:yesterday`.
// shortcut: English keywords and kind names only; Spotlight also takes the system language's (`tipo:imagen`). Add
// the localized ones from the .ftl files when the suggestion menu writes tokens.
pub fn parse(text: &str, today: i64) -> Query {
    let mut query = Query::default();
    for term in terms(text) {
        match criterion(&term, today) {
            Some(criterion) => query.criteria.push(criterion),
            None => query.words.push(term),
        }
    }
    query
}

// The words of `text`; double quotes keep spaces inside one (`name:"old notes"`).
fn terms(text: &str) -> Vec<String> {
    let (mut terms, mut current, mut quoted) = (Vec::new(), String::new(), false);
    for char in text.chars() {
        match char {
            '"' => quoted = !quoted,
            char if char.is_whitespace() && !quoted => {
                if !current.is_empty() {
                    terms.push(std::mem::take(&mut current));
                }
            }
            char => current.push(char),
        }
    }
    if !current.is_empty() {
        terms.push(current);
    }
    terms
}

fn criterion(term: &str, today: i64) -> Option<Criterion> {
    let (key, value) = term.split_once(':')?;
    if value.is_empty() {
        return None;
    }
    match key.to_lowercase().as_str() {
        "kind" => kind(value).map(Criterion::Kind),
        "tag" => Some(Criterion::Tag(value.to_owned())),
        "name" => Some(Criterion::Name(value.to_owned())),
        "date" | "modified" => date(DateField::Modified, value, today),
        "created" => date(DateField::Created, value, today),
        _ => None,
    }
}

fn kind(value: &str) -> Option<Kind> {
    Some(match value.to_lowercase().as_str() {
        "app" | "apps" | "application" | "applications" => Kind::Application,
        "archive" | "archives" => Kind::Archive,
        "document" | "documents" => Kind::Document,
        "folder" | "folders" => Kind::Folder,
        "image" | "images" | "picture" | "pictures" => Kind::Image,
        "movie" | "movies" | "video" | "videos" => Kind::Movie,
        "music" | "audio" => Kind::Music,
        "pdf" | "pdfs" => Kind::Pdf,
        "presentation" | "presentations" => Kind::Presentation,
        "text" => Kind::Text,
        _ => return None,
    })
}

fn date(field: DateField, value: &str, today: i64) -> Option<Criterion> {
    let (comparison, day) = [
        ("<=", Comparison::OnOrBefore),
        (">=", Comparison::OnOrAfter),
        ("<", Comparison::Before),
        (">", Comparison::After),
    ]
    .into_iter()
    .find_map(|(sign, comparison)| Some((comparison, value.strip_prefix(sign)?)))
    .unwrap_or((Comparison::On, value));
    let day = match day.to_lowercase().as_str() {
        "today" => today,
        "yesterday" => today - 1,
        day => civil_day(day)?,
    };
    Some(Criterion::Date(field, comparison, day))
}

// `YYYY-MM-DD` as days since 1970-01-01 (Howard Hinnant's days_from_civil).
fn civil_day(text: &str) -> Option<i64> {
    let mut parts = text.splitn(3, '-').map(str::parse::<i64>);
    let (year, month, day) = (
        parts.next()?.ok()?,
        parts.next()?.ok()?,
        parts.next()?.ok()?,
    );
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let day_of_year = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    Some(era * 146_097 + day_of_era - 719_468)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keywords_narrow_the_words_and_unknown_ones_stay_words() {
        let today = civil_day("2026-11-30").unwrap();
        let query = parse(
            r#"report kind:pdf tag:Rojo name:"old notes" modified:>=2026-11-01 created:yesterday color:red"#,
            today,
        );
        assert_eq!(query.words, ["report", "color:red"]);
        assert_eq!(
            query.criteria,
            [
                Criterion::Kind(Kind::Pdf),
                Criterion::Tag("Rojo".into()),
                Criterion::Name("old notes".into()),
                Criterion::Date(DateField::Modified, Comparison::OnOrAfter, today - 29),
                Criterion::Date(DateField::Created, Comparison::On, today - 1),
            ]
        );
        assert_eq!(parse("kind:spaceship", today).words, ["kind:spaceship"]);
    }

    #[test]
    fn days_count_from_1970_both_ways() {
        assert_eq!(civil_day("1970-01-01"), Some(0));
        assert_eq!(civil_day("2000-03-01"), Some(11_017));
        assert_eq!(civil_day("1969-12-31"), Some(-1));
        assert_eq!(civil_day("2026-13-01"), None);
        assert_eq!(
            day_of(UNIX_EPOCH + std::time::Duration::from_secs(86_400 * 3 + 5)),
            3
        );
    }
}

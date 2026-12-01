//! A Finder search: the typed words and the Spotlight keywords that narrow them (`kind:`, `tag:`, `name:`, `date:`,
//! `modified:`, `created:`, docs/finder-behavior/feature-catalogue.md "Spotlight keywords"). Each platform turns it
//! into its index's query: Spotlight on macOS, LocalSearch (or the walk) on Linux.

use std::borrow::Cow;
use std::time::{SystemTime, UNIX_EPOCH};

use bk::compact::SuggestionSection;

use crate::localize::tr;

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
    /// Spotlight's `-kind:pdf`: what does not meet the criterion.
    Not(Box<Criterion>),
    /// Spotlight's `kind:pdf OR kind:image`, Finder's «Alguna de las siguientes es verdadera»: any of them.
    Any(Vec<Criterion>),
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
    // `OR` joins the criteria on either side; beside a word it stays a word.
    let (mut after_criterion, mut joining) = (false, false);
    for term in terms(text) {
        if term == "OR" && after_criterion && !joining {
            joining = true;
            continue;
        }
        let next = negated_criterion(&term, today);
        after_criterion = next.is_some();
        match next {
            Some(next) if joining => match query.criteria.pop() {
                Some(Criterion::Any(mut any)) => {
                    any.push(next);
                    query.criteria.push(Criterion::Any(any));
                }
                Some(last) => query.criteria.push(Criterion::Any(vec![last, next])),
                None => query.criteria.push(next),
            },
            Some(next) => query.criteria.push(next),
            None => {
                query.words.extend(joining.then(|| "OR".to_owned()));
                query.words.push(term);
            }
        }
        joining = false;
    }
    query.words.extend(joining.then(|| "OR".to_owned()));
    query
}

// A keyword, or `-` and a keyword for its negation.
fn negated_criterion(term: &str, today: i64) -> Option<Criterion> {
    match term.strip_prefix('-') {
        Some(rest) => criterion(rest, today).map(|criterion| Criterion::Not(Box::new(criterion))),
        None => criterion(term, today),
    }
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

/// Days since 1970-01-01 as `YYYY-MM-DD`.
pub fn iso_date(day: i64) -> String {
    let (year, month, day) = civil(day);
    format!("{year:04}-{month:02}-{day:02}")
}

// Days since 1970-01-01 as year, month and day (Howard Hinnant's civil_from_days).
fn civil(day: i64) -> (i64, i64, i64) {
    let shifted = day + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    (year_of_era + era * 400 + i64::from(month <= 2), month, day)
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

/// A criteria row under the scope bar, as Finder's: its attribute, the operator chosen in its pop-up (a kind for
/// Kind) and its value (`SlicesStrings.strings`, docs/finder-behavior/search.md).
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// Tells rows apart while they are added and removed.
    pub id: u64,
    pub attribute: Attribute,
    pub operator: usize,
    pub value: String,
    pub unit: usize,
}

/// The attributes of the first pop-up, in Finder's order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Attribute {
    Kind,
    Modified,
    Created,
    Name,
    Contents,
}

pub const ATTRIBUTES: [Attribute; 5] = [
    Attribute::Kind,
    Attribute::Modified,
    Attribute::Created,
    Attribute::Name,
    Attribute::Contents,
];

/// Kind's second pop-up: «cualquiera», then the kinds.
pub const ROW_KINDS: [Option<Kind>; 11] = [
    None,
    Some(Kind::Application),
    Some(Kind::Archive),
    Some(Kind::Document),
    Some(Kind::Folder),
    Some(Kind::Image),
    Some(Kind::Movie),
    Some(Kind::Music),
    Some(Kind::Pdf),
    Some(Kind::Presentation),
    Some(Kind::Text),
];

/// A date's operator pop-up, in Finder's order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DateOperator {
    WithinLast,
    Exactly,
    Before,
    After,
    Today,
    Yesterday,
    ThisWeek,
    ThisMonth,
    ThisYear,
}

pub const DATE_OPERATORS: [DateOperator; 9] = [
    DateOperator::WithinLast,
    DateOperator::Exactly,
    DateOperator::Before,
    DateOperator::After,
    DateOperator::Today,
    DateOperator::Yesterday,
    DateOperator::ThisWeek,
    DateOperator::ThisMonth,
    DateOperator::ThisYear,
];

/// «en los últimos N» days, weeks, months or years, as days.
pub const UNIT_DAYS: [i64; 4] = [1, 7, 30, 365];

impl Row {
    pub fn new(id: u64) -> Self {
        Row {
            id,
            attribute: Attribute::Kind,
            operator: 0,
            value: String::new(),
            unit: 0,
        }
    }

    /// The row as the keyword `parse` reads; None while it narrows nothing (Kind «cualquiera», an empty value).
    pub fn keyword(&self, today: i64) -> Option<String> {
        let quoted = |value: &str| format!("\"{}\"", value.replace('"', ""));
        let value = self.value.trim();
        match self.attribute {
            Attribute::Kind => ROW_KINDS
                .get(self.operator)
                .copied()
                .flatten()
                .map(|kind| format!("kind:{}", kind_keyword(kind))),
            Attribute::Name => (!value.is_empty()).then(|| format!("name:{}", quoted(value))),
            Attribute::Contents => (!value.is_empty()).then(|| quoted(value)),
            Attribute::Modified => date_keyword("modified", self, today),
            Attribute::Created => date_keyword("created", self, today),
        }
    }
}

/// The suggestions under the search field for `text`, as Finder's «Sugerencias de búsqueda»
/// (toolbar-buttons.md §7): the name, the kinds and tags whose names start with the text, then the contents.
pub fn suggestions(text: &str, tags: &[String]) -> Vec<SuggestionSection> {
    let text = text.trim();
    if text.is_empty() {
        return Vec::new();
    }
    let lower = text.to_lowercase();
    let starts = |name: &str| name.to_lowercase().starts_with(&lower);
    let kinds = ROW_KINDS
        .iter()
        .flatten()
        .filter(|kind| starts(kind_label(**kind)))
        .map(|kind| {
            (
                format!("kind:{}", kind_keyword(*kind)),
                kind_label(*kind).into(),
            )
        })
        .collect();
    let tags = tags
        .iter()
        .filter(|tag| starts(tag))
        .map(|tag| (format!("tag:{tag}"), Cow::Owned(tag.clone())))
        .collect();
    vec![
        (
            tr!("suggestions-filenames").into(),
            vec![("name".into(), tr!("suggestion-name", text = text).into())],
        ),
        (tr!("suggestions-kinds").into(), kinds),
        (tr!("suggestions-tags").into(), tags),
        (
            tr!("suggestions-contents").into(),
            vec![(
                "contents".into(),
                tr!("suggestion-contents", text = text).into(),
            )],
        ),
    ]
}

/// The token a chosen suggestion leaves in the field for `text`: its label and the keyword it searches as.
pub fn token(id: &str, text: &str) -> Option<(String, String)> {
    let text = text.trim().replace('"', "");
    if let Some(tag) = id.strip_prefix("tag:") {
        return Some((tag.to_owned(), format!("tag:\"{tag}\"")));
    }
    if let Some(Criterion::Kind(kind)) = criterion(id, 0) {
        return Some((kind_label(kind).to_owned(), id.to_owned()));
    }
    match id {
        "name" => Some((
            tr!("token-name", text = text.clone()),
            format!("name:\"{text}\""),
        )),
        "contents" => Some((
            tr!("token-contents", text = text.clone()),
            format!("\"{text}\""),
        )),
        _ => None,
    }
}

/// A saved search's text as the field shows it again: its name, kind and tag keywords as tokens (label, keyword), the
/// rest as typed text. A text with `OR` or `-` stays whole, since tokens would take those terms out of their group.
pub fn tokens_of(text: &str) -> (Vec<(String, String)>, String) {
    let terms = terms(text);
    if terms
        .iter()
        .any(|term| term == "OR" || term.starts_with('-'))
    {
        return (Vec::new(), text.to_owned());
    }
    let (mut tokens, mut rest) = (Vec::new(), Vec::new());
    for term in terms {
        let made = match term.split_once(':') {
            Some(("name", name)) => token("name", name),
            Some(("kind" | "tag", _)) => token(&term, ""),
            _ => None,
        };
        match made {
            Some(made) => tokens.push(made),
            None if term.contains(' ') => rest.push(format!("\"{term}\"")),
            None => rest.push(term),
        }
    }
    (tokens, rest.join(" "))
}

fn kind_label(kind: Kind) -> &'static str {
    match kind {
        Kind::Application => tr!("criteria-kind-application"),
        Kind::Archive => tr!("criteria-kind-archive"),
        Kind::Document => tr!("criteria-kind-document"),
        Kind::Folder => tr!("criteria-kind-folder"),
        Kind::Image => tr!("criteria-kind-image"),
        Kind::Movie => tr!("criteria-kind-movie"),
        Kind::Music => tr!("criteria-kind-music"),
        Kind::Pdf => tr!("criteria-kind-pdf"),
        Kind::Presentation => tr!("criteria-kind-presentation"),
        Kind::Text => tr!("criteria-kind-text"),
    }
}

fn kind_keyword(kind: Kind) -> &'static str {
    match kind {
        Kind::Application => "application",
        Kind::Archive => "archive",
        Kind::Document => "document",
        Kind::Folder => "folder",
        Kind::Image => "image",
        Kind::Movie => "movie",
        Kind::Music => "music",
        Kind::Pdf => "pdf",
        Kind::Presentation => "presentation",
        Kind::Text => "text",
    }
}

fn date_keyword(key: &str, row: &Row, today: i64) -> Option<String> {
    let (year, _, day) = civil(today);
    let value = row.value.trim();
    let since = |first: i64| Some(format!("{key}:>={}", iso_date(first)));
    match DATE_OPERATORS.get(row.operator)? {
        DateOperator::WithinLast => {
            let count: i64 = value.parse().ok().filter(|count| *count > 0)?;
            since(today - count * UNIT_DAYS.get(row.unit)?)
        }
        DateOperator::Exactly => civil_day(value).map(|_| format!("{key}:{value}")),
        DateOperator::Before => civil_day(value).map(|_| format!("{key}:<{value}")),
        DateOperator::After => civil_day(value).map(|_| format!("{key}:>{value}")),
        DateOperator::Today => Some(format!("{key}:today")),
        DateOperator::Yesterday => Some(format!("{key}:yesterday")),
        // 1970-01-01 was a Thursday: a week starts on Monday, as the ISO calendar's.
        DateOperator::ThisWeek => since(today - (today + 3).rem_euclid(7)),
        DateOperator::ThisMonth => since(today - (day - 1)),
        DateOperator::ThisYear => since(civil_day(&format!("{year}-01-01"))?),
    }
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
        assert_eq!(
            parse(
                "kind:pdf OR kind:image OR tag:Rojo -name:borrador notes OR",
                today
            ),
            Query {
                words: vec!["notes".into(), "OR".into()],
                criteria: vec![
                    Criterion::Any(vec![
                        Criterion::Kind(Kind::Pdf),
                        Criterion::Kind(Kind::Image),
                        Criterion::Tag("Rojo".into()),
                    ]),
                    Criterion::Not(Box::new(Criterion::Name("borrador".into()))),
                ],
            }
        );
    }

    #[test]
    fn criteria_rows_become_keywords_and_empty_ones_none() {
        let today = civil_day("2026-11-30").unwrap();
        let row = |attribute, operator, value: &str, unit| Row {
            id: 0,
            attribute,
            operator,
            value: value.into(),
            unit,
        };
        assert_eq!(
            row(Attribute::Kind, 8, "", 0).keyword(today).as_deref(),
            Some("kind:pdf")
        );
        assert_eq!(row(Attribute::Kind, 0, "", 0).keyword(today), None);
        assert_eq!(
            row(Attribute::Name, 0, "old notes", 0)
                .keyword(today)
                .as_deref(),
            Some("name:\"old notes\"")
        );
        assert_eq!(row(Attribute::Contents, 0, " ", 0).keyword(today), None);
        assert_eq!(
            row(Attribute::Modified, 0, "2", 1)
                .keyword(today)
                .as_deref(),
            Some("modified:>=2026-11-16")
        );
        assert_eq!(
            row(Attribute::Created, 2, "2026-01-05", 0)
                .keyword(today)
                .as_deref(),
            Some("created:<2026-01-05")
        );
        assert_eq!(
            row(Attribute::Modified, 6, "", 0).keyword(today).as_deref(),
            Some("modified:>=2026-11-30")
        );
        assert_eq!(
            row(Attribute::Modified, 7, "", 0).keyword(today).as_deref(),
            Some("modified:>=2026-11-01")
        );
        assert_eq!(
            row(Attribute::Modified, 8, "", 0).keyword(today).as_deref(),
            Some("modified:>=2026-01-01")
        );
        let parsed = parse(
            &row(Attribute::Name, 0, "old notes", 0)
                .keyword(today)
                .unwrap(),
            today,
        );
        assert_eq!(parsed.criteria, [Criterion::Name("old notes".into())]);
    }

    #[test]
    fn suggestions_offer_the_name_matching_kinds_and_tags_then_contents_and_leave_tokens() {
        let ids = |text: &str| -> Vec<String> {
            suggestions(text, &["Rojo".into(), "Trabajo".into()])
                .into_iter()
                .flat_map(|(_, rows)| rows.into_iter().map(|(id, _)| id))
                .collect()
        };
        assert!(ids("  ").is_empty());
        assert_eq!(ids("ro"), ["name", "tag:Rojo", "contents"]);
        assert_eq!(ids("PD"), ["name", "kind:pdf", "contents"]);
        let today = 0;
        let keywords = ["name", "contents", "kind:pdf", "tag:Rojo"]
            .map(|id| token(id, r#"my "notes""#).unwrap().1)
            .join(" ");
        assert_eq!(
            parse(&keywords, today),
            Query {
                words: vec!["my notes".into()],
                criteria: vec![
                    Criterion::Name("my notes".into()),
                    Criterion::Kind(Kind::Pdf),
                    Criterion::Tag("Rojo".into()),
                ],
            }
        );
        assert_eq!(token("nothing", "x"), None);
    }

    #[test]
    fn a_saved_text_gives_back_its_tokens_and_keeps_the_rest_typed() {
        let (tokens, rest) =
            tokens_of(r#"name:"old notes" kind:pdf "two words" modified:>=2026-11-01 tag:Rojo"#);
        let keywords: Vec<&str> = tokens.iter().map(|(_, keyword)| keyword.as_str()).collect();
        assert_eq!(
            keywords,
            [r#"name:"old notes""#, "kind:pdf", r#"tag:"Rojo""#]
        );
        assert_eq!(rest, r#""two words" modified:>=2026-11-01"#);
        assert_eq!(
            tokens_of("kind:pdf OR kind:image"),
            (Vec::new(), "kind:pdf OR kind:image".to_owned())
        );
    }

    #[test]
    fn days_count_from_1970_both_ways() {
        assert_eq!(civil_day("1970-01-01"), Some(0));
        assert_eq!(civil_day("2000-03-01"), Some(11_017));
        assert_eq!(civil_day("1969-12-31"), Some(-1));
        assert_eq!(civil_day("2026-13-01"), None);
        assert_eq!(iso_date(-1), "1969-12-31");
        assert_eq!(iso_date(civil_day("2026-02-28").unwrap() + 1), "2026-03-01");
        assert_eq!(
            day_of(UNIX_EPOCH + std::time::Duration::from_secs(86_400 * 3 + 5)),
            3
        );
    }
}

//! Dates as `Intl.DateTimeFormat(lang, …).format(date)` writes them in Node 22 (ICU 78), for the
//! three styles v1's reports and notebooks use, in English and Spanish. v1's
//! `src/report/report.differential.test.ts` held them to Node's Intl over many dates.
//!
//! The browser writes local time by its time zone's rules; here local time is UTC moved by a fixed
//! offset, which the caller gives (minutes east of UTC, `-date.getTimezoneOffset()`), so a date on
//! the other side of a change to or from summer time is an hour off from what v1 shows.

use statlab_data::js;

use crate::i18n::Lang;

/// The `dateStyle` and `timeStyle` options v1 passes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DateStyle {
    /// `{ dateStyle: 'medium', timeStyle: 'short' }`: "Dec 3, 2026, 2:30 PM", "3 dic 2026, 14:30".
    MediumShort,
    /// `{ dateStyle: 'long' }`: "December 3, 2026", "3 de diciembre de 2026".
    Long,
    /// `{ dateStyle: 'long', timeStyle: 'short' }`: "December 3, 2026 at 2:30 PM", "3 de diciembre de 2026 a las 14:30".
    LongShort,
}

const MONTHS_EN: [&str; 12] =
    ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const SHORT_EN: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const MONTHS_ES: [&str; 12] =
    ["enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre"];
const SHORT_ES: [&str; 12] = ["ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sept", "oct", "nov", "dic"];

/// A time (milliseconds since 1970, a valid `Date`) in the local time `offset` minutes east of UTC.
pub fn format_date(time: f64, offset: f64, lang: Lang, style: DateStyle) -> String {
    let local = time + offset * 60_000.0;
    let days = (local / js::DAY_MS).floor();
    let within = local - days * js::DAY_MS;
    let (year, month, day) = js::civil_from_days(days as i64);
    let hours = (within / 3_600_000.0).floor() as i64;
    let minutes = ((within / 60_000.0).floor() as i64) % 60;
    // Years before 1 count back from 1 BC, without the era.
    let year = if year <= 0 { 1 - year } else { year };
    let month = (month - 1) as usize;
    match lang {
        Lang::En => {
            let clock = format!("{}:{minutes:02} {}", if hours % 12 == 0 { 12 } else { hours % 12 }, if hours < 12 { "AM" } else { "PM" });
            match style {
                DateStyle::MediumShort => format!("{} {day}, {year}, {clock}", SHORT_EN[month]),
                DateStyle::Long => format!("{} {day}, {year}", MONTHS_EN[month]),
                DateStyle::LongShort => format!("{} {day}, {year} at {clock}", MONTHS_EN[month]),
            }
        }
        Lang::Es => {
            let clock = format!("{hours}:{minutes:02}");
            match style {
                DateStyle::MediumShort => format!("{day} {} {year}, {clock}", SHORT_ES[month]),
                DateStyle::Long => format!("{day} de {} de {year}", MONTHS_ES[month]),
                DateStyle::LongShort => format!("{day} de {} de {year} a las {clock}", MONTHS_ES[month]),
            }
        }
    }
}

//! How the person's region writes numbers and dates (v1's `regional.ts`). The browser's locale
//! decides it; reading that locale stays in the interface, which R8 brings to Rust.

use serde::{Deserialize, Serialize};

/// Order of day, month and year in a numeric date such as 02/12/2026.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DateOrder {
    Dmy,
    Mdy,
    Ymd,
}

/// The decimal separator: `.` or `,`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Decimal {
    #[serde(rename = ".")]
    Point,
    #[serde(rename = ",")]
    Comma,
}

/// How the person's region writes numbers and dates. It follows the browser's locale, not the
/// interface language: an engineer in Spain reads the English interface but still types 10,25.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Regional {
    pub decimal: Decimal,
    pub date_order: DateOrder,
}

pub const DEFAULT_REGIONAL: Regional = Regional { decimal: Decimal::Point, date_order: DateOrder::Mdy };

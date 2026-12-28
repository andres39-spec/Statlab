//! Example 7: a coffee roastery's demand and taste. Five years of monthly sales with the
//! promotion spend beside them, the roaster's exhaust temperature minute by minute, a tasting
//! panel's scores of 18 coffees on six attributes, and 40 answers to a customer survey: the data of
//! P9's time series and multivariate commands, and of P11's ARIMA and Dickey-Fuller test.

use statlab_data::worksheet::{CellValue, ColumnType, Value};

use statlab_data::json::Js;

use super::example::{ColumnValues, Example, ExampleColumn, ExampleItem, names, note, number, object, step, text};
use crate::i18n::Localized;

fn named(en: &'static str, es: &'static str) -> Localized {
    Localized { en, es }
}

fn numeric(key: &'static str, name: Localized, values: &[f64]) -> ExampleColumn {
    let cells: Vec<CellValue> = values.iter().map(|&v| Some(Value::Number(v))).collect();
    ExampleColumn { key, name, kind: ColumnType::Numeric, values: Some(ColumnValues::Same(cells)), formula: None }
}

/// A text column whose cells read the same in both languages.
fn labels(key: &'static str, name: Localized, values: &[&str]) -> ExampleColumn {
    let cells: Vec<CellValue> = values.iter().map(|v| Some(Value::Text((*v).to_owned()))).collect();
    ExampleColumn { key, name, kind: ColumnType::Text, values: Some(ColumnValues::Same(cells)), formula: None }
}

/// Bags of coffee sold each month, January 2022 to December 2026.
const SALES: [f64; 60] = [
    1181.0, 1215.0, 1267.0, 1281.0, 1215.0, 1136.0, 1249.0, 1149.0, 1258.0, 1554.0, 1673.0, 1994.0, 1392.0, 1232.0, 1498.0, 1392.0, 1421.0,
    1322.0, 1341.0, 1326.0, 1554.0, 1774.0, 1832.0, 2411.0, 1481.0, 1532.0, 1520.0, 1753.0, 1651.0, 1439.0, 1537.0, 1562.0, 1627.0, 1908.0,
    2060.0, 2568.0, 1665.0, 1670.0, 1804.0, 1880.0, 1892.0, 1806.0, 1729.0, 1839.0, 2016.0, 2308.0, 2498.0, 3164.0, 1881.0, 1910.0, 2160.0,
    1992.0, 2050.0, 1954.0, 1999.0, 1988.0, 2097.0, 2446.0, 2682.0, 3532.0,
];
/// What each month spent on promotion, thousands of dollars.
const PROMOTION: [f64; 60] = [
    9.0, 8.2, 7.4, 2.6, 5.4, 8.8, 5.0, 2.0, 11.1, 6.4, 2.6, 7.1, 3.0, 9.8, 4.7, 6.8, 6.5, 6.4, 4.0, 5.7, 10.7, 3.5, 6.2, 4.3, 9.4, 2.0,
    9.2, 6.4, 2.9, 9.2, 6.5, 3.2, 8.5, 2.2, 2.0, 5.6, 6.8, 7.5, 9.0, 11.5, 11.9, 5.7, 11.4, 6.5, 11.9, 10.6, 11.5, 4.5, 6.8, 11.3, 3.5,
    6.6, 6.6, 10.6, 6.0, 2.3, 6.6, 5.7, 10.2, 4.9,
];
/// The roaster's exhaust temperature, °C, read every minute through one batch.
const EXHAUST: [f64; 120] = [
    215.0, 213.9, 212.6, 213.7, 213.6, 213.6, 216.2, 217.6, 218.9, 216.7, 215.9, 215.7, 215.6, 214.7, 214.3, 215.9, 215.5, 215.3, 214.0,
    214.5, 216.0, 216.3, 215.8, 219.4, 217.2, 215.9, 212.7, 213.9, 214.4, 212.5, 212.1, 213.6, 213.1, 212.6, 216.0, 215.7, 216.3, 218.6,
    218.1, 218.2, 219.4, 219.5, 218.3, 217.1, 213.7, 213.2, 215.9, 215.7, 213.5, 214.6, 214.0, 212.2, 214.3, 213.5, 213.1, 214.2, 213.2,
    212.5, 214.3, 215.2, 213.8, 212.8, 213.9, 215.2, 215.3, 214.8, 213.1, 213.6, 214.0, 213.4, 213.4, 212.6, 213.2, 214.7, 214.5, 213.4,
    216.1, 217.2, 217.1, 218.8, 217.4, 217.6, 216.8, 219.2, 219.3, 218.4, 218.5, 216.8, 217.7, 218.1, 217.8, 218.1, 216.5, 217.2, 217.0,
    215.9, 214.6, 215.5, 217.6, 219.7, 217.0, 216.6, 214.7, 213.8, 217.1, 215.9, 215.1, 214.5, 216.6, 214.1, 211.3, 212.9, 211.8, 211.9,
    211.9, 210.4, 214.9, 215.5, 212.8, 213.3,
];
const ACIDITY: [f64; 18] = [8.3, 7.6, 8.0, 8.4, 7.4, 6.5, 5.3, 4.8, 5.6, 5.4, 6.3, 5.8, 3.8, 5.0, 5.0, 4.5, 4.3, 5.3];
const AROMA: [f64; 18] = [8.0, 7.6, 7.3, 7.6, 6.5, 6.7, 7.0, 6.0, 6.6, 6.1, 6.6, 6.6, 4.6, 4.4, 5.1, 4.8, 4.4, 5.0];
const SWEETNESS: [f64; 18] = [7.7, 7.2, 7.7, 7.5, 7.6, 6.5, 6.0, 4.7, 5.8, 6.0, 5.6, 6.0, 4.6, 5.6, 4.9, 5.2, 4.2, 5.0];
const BODY: [f64; 18] = [4.8, 4.2, 4.3, 4.6, 3.7, 5.0, 7.9, 7.1, 6.5, 7.3, 6.8, 7.0, 6.2, 4.7, 4.9, 6.1, 6.0, 6.0];
const BITTERNESS: [f64; 18] = [4.4, 4.4, 4.4, 4.7, 3.8, 5.2, 8.6, 6.9, 7.5, 7.4, 7.0, 8.0, 6.7, 4.7, 6.6, 5.7, 5.6, 5.6];
const AFTERTASTE: [f64; 18] = [5.6, 5.6, 6.3, 6.3, 4.8, 6.5, 7.5, 6.4, 6.5, 7.8, 6.7, 7.1, 5.2, 4.2, 5.0, 5.7, 4.7, 5.1];
/// A customer survey: 40 answers to six statements, from 1 (disagree) to 5 (agree).
const Q1: [f64; 40] = [
    3.0, 2.0, 3.0, 2.0, 3.0, 3.0, 4.0, 5.0, 5.0, 4.0, 4.0, 5.0, 3.0, 2.0, 3.0, 5.0, 3.0, 4.0, 4.0, 3.0, 2.0, 4.0, 4.0, 5.0, 2.0, 2.0, 3.0,
    4.0, 3.0, 4.0, 3.0, 4.0, 3.0, 1.0, 3.0, 3.0, 3.0, 3.0, 1.0, 4.0,
];
const Q2: [f64; 40] = [
    4.0, 3.0, 4.0, 2.0, 3.0, 3.0, 4.0, 4.0, 4.0, 4.0, 5.0, 3.0, 4.0, 3.0, 2.0, 4.0, 2.0, 3.0, 3.0, 3.0, 5.0, 5.0, 4.0, 5.0, 3.0, 4.0, 2.0,
    4.0, 3.0, 3.0, 4.0, 4.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 4.0,
];
const Q3: [f64; 40] = [
    3.0, 3.0, 2.0, 2.0, 4.0, 2.0, 4.0, 5.0, 3.0, 2.0, 4.0, 4.0, 3.0, 3.0, 3.0, 3.0, 4.0, 4.0, 4.0, 3.0, 3.0, 5.0, 5.0, 4.0, 1.0, 4.0, 3.0,
    4.0, 2.0, 4.0, 4.0, 5.0, 4.0, 3.0, 3.0, 3.0, 4.0, 4.0, 3.0, 4.0,
];
const Q4: [f64; 40] = [
    2.0, 4.0, 4.0, 5.0, 1.0, 3.0, 1.0, 5.0, 3.0, 3.0, 3.0, 2.0, 3.0, 3.0, 2.0, 3.0, 3.0, 2.0, 4.0, 2.0, 5.0, 3.0, 4.0, 4.0, 2.0, 4.0, 2.0,
    4.0, 4.0, 1.0, 5.0, 4.0, 3.0, 3.0, 5.0, 3.0, 3.0, 3.0, 3.0, 3.0,
];
const Q5: [f64; 40] = [
    3.0, 3.0, 3.0, 2.0, 4.0, 3.0, 3.0, 4.0, 5.0, 3.0, 4.0, 4.0, 4.0, 2.0, 4.0, 4.0, 2.0, 4.0, 4.0, 1.0, 3.0, 3.0, 4.0, 5.0, 2.0, 2.0, 3.0,
    3.0, 5.0, 5.0, 4.0, 3.0, 4.0, 3.0, 3.0, 4.0, 4.0, 4.0, 2.0, 3.0,
];
const Q6: [f64; 40] = [
    3.0, 3.0, 3.0, 1.0, 2.0, 5.0, 3.0, 5.0, 5.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 4.0, 2.0, 4.0, 3.0, 2.0, 3.0, 4.0, 5.0, 4.0, 1.0, 3.0, 3.0,
    3.0, 2.0, 3.0, 4.0, 4.0, 3.0, 2.0, 3.0, 3.0, 3.0, 3.0, 3.0, 5.0,
];
const MONTHS: [&str; 60] = [
    "2022-01", "2022-02", "2022-03", "2022-04", "2022-05", "2022-06", "2022-07", "2022-08", "2022-09", "2022-10", "2022-11", "2022-12",
    "2023-01", "2023-02", "2023-03", "2023-04", "2023-05", "2023-06", "2023-07", "2023-08", "2023-09", "2023-10", "2023-11", "2023-12",
    "2024-01", "2024-02", "2024-03", "2024-04", "2024-05", "2024-06", "2024-07", "2024-08", "2024-09", "2024-10", "2024-11", "2024-12",
    "2025-01", "2025-02", "2025-03", "2025-04", "2025-05", "2025-06", "2025-07", "2025-08", "2025-09", "2025-10", "2025-11", "2025-12",
    "2026-01", "2026-02", "2026-03", "2026-04", "2026-05", "2026-06", "2026-07", "2026-08", "2026-09", "2026-10", "2026-11", "2026-12",
];
const COFFEES: [&str; 18] =
    ["K01", "K02", "K03", "K04", "K05", "K06", "K07", "K08", "K09", "K10", "K11", "K12", "K13", "K14", "K15", "K16", "K17", "K18"];

// P11: how the 18 coffees were roasted and, last, a bag whose label fell off, with the lab's three
// quick readings of each: the brew's pH, the ground coffee's color (higher is lighter) and its
// dissolved solids.
const LIGHT: Localized = Localized { en: "Light", es: "Claro" };
const DARK: Localized = Localized { en: "Dark", es: "Oscuro" };
const DECAF: Localized = Localized { en: "Decaf", es: "Descafeinado" };
const ROASTS: [Option<Localized>; 19] = [
    Some(LIGHT),
    Some(LIGHT),
    Some(LIGHT),
    Some(LIGHT),
    Some(LIGHT),
    Some(LIGHT),
    Some(DARK),
    Some(DARK),
    Some(DARK),
    Some(DARK),
    Some(DARK),
    Some(DARK),
    Some(DECAF),
    Some(DECAF),
    Some(DECAF),
    Some(DECAF),
    Some(DECAF),
    Some(DECAF),
    None,
];
const PH: [f64; 19] = [4.87, 4.94, 5.09, 4.98, 4.81, 5.0, 5.27, 5.36, 5.17, 5.35, 5.31, 5.45, 5.28, 5.25, 5.07, 5.43, 5.06, 5.29, 5.3];
const COLOR: [f64; 19] = [72.0, 69.0, 70.0, 70.0, 76.0, 73.0, 56.0, 36.0, 47.0, 42.0, 52.0, 34.0, 58.0, 61.0, 51.0, 66.0, 61.0, 66.0, 55.0];
const SOLIDS: [f64; 19] = [1.32, 1.16, 1.18, 1.22, 1.3, 1.31, 1.35, 1.36, 1.35, 1.36, 1.39, 1.4, 1.34, 1.14, 1.16, 1.22, 1.1, 1.15, 1.24];
// P11: a year of complaints, by what was wrong and where the bag was bought.
const STALE: Localized = Localized { en: "Stale taste", es: "Sabor rancio" };
const LATE: Localized = Localized { en: "Late delivery", es: "Entrega tardía" };
const GRIND: Localized = Localized { en: "Wrong grind", es: "Molienda equivocada" };
const TORN: Localized = Localized { en: "Torn bag", es: "Bolsa rota" };
const PRICE: Localized = Localized { en: "Wrong price", es: "Precio equivocado" };
const WEB: Localized = Localized { en: "Web shop", es: "Tienda web" };
const SUBSCRIPTION: Localized = Localized { en: "Subscription", es: "Suscripción" };
const SUPERMARKET: Localized = Localized { en: "Supermarket", es: "Supermercado" };
const CAFE: Localized = Localized { en: "Cafés", es: "Cafeterías" };
const COMPLAINT: [Option<Localized>; 20] = [
    Some(STALE),
    Some(STALE),
    Some(STALE),
    Some(STALE),
    Some(LATE),
    Some(LATE),
    Some(LATE),
    Some(LATE),
    Some(GRIND),
    Some(GRIND),
    Some(GRIND),
    Some(GRIND),
    Some(TORN),
    Some(TORN),
    Some(TORN),
    Some(TORN),
    Some(PRICE),
    Some(PRICE),
    Some(PRICE),
    Some(PRICE),
];
const CHANNEL: [Option<Localized>; 20] = [
    Some(WEB),
    Some(SUBSCRIPTION),
    Some(SUPERMARKET),
    Some(CAFE),
    Some(WEB),
    Some(SUBSCRIPTION),
    Some(SUPERMARKET),
    Some(CAFE),
    Some(WEB),
    Some(SUBSCRIPTION),
    Some(SUPERMARKET),
    Some(CAFE),
    Some(WEB),
    Some(SUBSCRIPTION),
    Some(SUPERMARKET),
    Some(CAFE),
    Some(WEB),
    Some(SUBSCRIPTION),
    Some(SUPERMARKET),
    Some(CAFE),
];
const COMPLAINTS: [f64; 20] =
    [14.0, 9.0, 38.0, 12.0, 41.0, 36.0, 2.0, 11.0, 22.0, 8.0, 5.0, 25.0, 18.0, 12.0, 21.0, 4.0, 6.0, 5.0, 19.0, 7.0];

/// A text column with its cells in each language, an empty one for none.
fn translated(key: &'static str, name: Localized, values: &'static [Option<Localized>]) -> ExampleColumn {
    let cells = move |lang: crate::i18n::Lang| values.iter().map(|v| v.map(|v| Value::Text(v.get(lang).to_owned()))).collect();
    ExampleColumn { key, name, kind: ColumnType::Text, values: Some(ColumnValues::ByLang(Box::new(cells))), formula: None }
}

pub fn coffee_roastery() -> Example {
    Example {
        id: "coffee-roastery",
        file: named("coffee-roastery", "tostaduria-de-cafe"),
        title: named("A coffee roastery’s demand and taste", "Demanda y sabor en una tostaduría de café"),
        summary: named(
            "How fast is demand for a small roastery’s coffee growing, how strong is its holiday peak, and what will the next year bring? Five years of monthly sales, the promotion spend beside them, the roaster’s exhaust temperature minute by minute, a tasting panel’s scores of 18 coffees, the lab’s readings of them, the complaints by sales channel and 40 answers to a customer survey.",
            "¿Qué tan rápido crece la demanda del café de una tostaduría pequeña, qué tan fuerte es su pico de fin de año y qué traerá el próximo año? Cinco años de ventas mensuales, el gasto en promoción junto a ellas, la temperatura de salida del tostador minuto a minuto, las calificaciones de un panel de cata a 18 cafés, las lecturas del laboratorio, las quejas por canal de venta y 40 respuestas a una encuesta de clientes.",
        ),
        columns: vec![
            labels("month", named("Month", "Mes"), &MONTHS),
            numeric("sales", named("Bags sold", "Bolsas vendidas"), &SALES),
            numeric("promotion", named("Promotion k$", "Promoción miles $"), &PROMOTION),
            numeric("exhaust", named("Exhaust °C", "Salida °C"), &EXHAUST),
            labels("coffee", named("Coffee", "Café"), &COFFEES),
            numeric("acidity", named("Acidity", "Acidez"), &ACIDITY),
            numeric("aroma", named("Aroma", "Aroma"), &AROMA),
            numeric("sweetness", named("Sweetness", "Dulzor"), &SWEETNESS),
            numeric("body", named("Body", "Cuerpo"), &BODY),
            numeric("bitterness", named("Bitterness", "Amargor"), &BITTERNESS),
            numeric("aftertaste", named("Aftertaste", "Retrogusto"), &AFTERTASTE),
            numeric("q1", named("Fresh taste", "Sabor fresco"), &Q1),
            numeric("q2", named("Fair price", "Precio justo"), &Q2),
            numeric("q3", named("Would recommend", "Lo recomendaría"), &Q3),
            numeric("q4", named("Packaging", "Empaque"), &Q4),
            numeric("q5", named("Consistent quality", "Calidad constante"), &Q5),
            numeric("q6", named("Fast delivery", "Entrega rápida"), &Q6),
            // P11: how each coffee was roasted, with three lab readings, and complaints by channel.
            translated("roast", named("Roast type", "Tipo de tueste"), &ROASTS),
            numeric("ph", named("pH", "pH"), &PH),
            numeric("colour", named("Roast color", "Color de tueste"), &COLOR),
            numeric("solids", named("Dissolved solids %", "Sólidos disueltos %"), &SOLIDS),
            translated("complaint", named("Complaint", "Queja"), &COMPLAINT),
            translated("channel", named("Channel", "Canal"), &CHANNEL),
            numeric("complaints", named("Complaints", "Quejas"), &COMPLAINTS),
        ],
        givens: &["2027"],
        items: vec![
            INTRO,
            step("graph.time-series", |c, _| object([("columns", names(c, ["sales"])), ("stamp", text(c("month")))])),
            TIME_SERIES,
            step("stat.time-series.trend", |c, _| {
                object([("column", text(c("sales"))), ("model", text("exponential")), ("forecasts", number(12.0))])
            }),
            TREND,
            step("stat.time-series.decomposition", |c, _| {
                object([
                    ("column", text(c("sales"))),
                    ("length", number(12.0)),
                    ("model", text("multiplicative")),
                    ("forecasts", number(12.0)),
                ])
            }),
            DECOMPOSITION,
            step("stat.time-series.moving-average", |c, _| {
                object([("column", text(c("sales"))), ("length", number(12.0)), ("forecasts", number(12.0))])
            }),
            MOVING_AVERAGE,
            step("stat.time-series.double-exponential", |c, _| object([("column", text(c("sales"))), ("forecasts", number(12.0))])),
            DOUBLE_EXPONENTIAL,
            step("stat.time-series.winters", |c, _| {
                object([
                    ("column", text(c("sales"))),
                    ("length", number(12.0)),
                    ("model", text("multiplicative")),
                    ("forecasts", number(12.0)),
                ])
            }),
            WINTERS,
            step("stat.time-series.cross-correlation", |c, _| object([("x", text(c("promotion"))), ("y", text(c("sales")))])),
            step("stat.time-series.cross-correlation", |c, _| {
                object([("x", text(c("promotion"))), ("y", text(c("sales"))), ("lags", number(6.0)), ("difference", number(12.0))])
            }),
            CROSS_CORRELATION,
            step("stat.time-series.autocorrelation", |c, _| object([("column", text(c("exhaust")))])),
            AUTOCORRELATION,
            step("stat.time-series.partial-autocorrelation", |c, _| object([("column", text(c("exhaust")))])),
            PARTIAL_AUTOCORRELATION,
            step("stat.time-series.single-exponential", |c, _| object([("column", text(c("exhaust"))), ("forecasts", number(5.0))])),
            SINGLE_EXPONENTIAL,
            step("stat.multivariate.principal-components", |c, _| {
                object([("columns", names(c, ["acidity", "aroma", "sweetness", "body", "bitterness", "aftertaste"]))])
            }),
            PRINCIPAL_COMPONENTS,
            step("stat.multivariate.cluster-observations", |c, _| {
                object([
                    ("columns", names(c, ["acidity", "aroma", "sweetness", "body", "bitterness", "aftertaste"])),
                    ("labels", text(c("coffee"))),
                    ("standardize", Js::Bool(true)),
                    ("distance", text("squaredEuclidean")),
                    ("linkage", text("ward")),
                    ("partition", text("clusters")),
                    ("clusters", number(3.0)),
                ])
            }),
            CLUSTER_OBSERVATIONS,
            step("stat.multivariate.cluster-variables", |c, _| {
                object([
                    ("columns", names(c, ["acidity", "aroma", "sweetness", "body", "bitterness", "aftertaste"])),
                    ("distance", text("correlation")),
                    ("linkage", text("average")),
                    ("partition", text("clusters")),
                    ("clusters", number(3.0)),
                ])
            }),
            CLUSTER_VARIABLES,
            step("stat.multivariate.item", |c, _| object([("columns", names(c, ["q1", "q2", "q3", "q4", "q5", "q6"]))])),
            ITEM_ANALYSIS,
            // P11: MANOVA, factor analysis, discriminant analysis and correspondence analysis.
            step("stat.anova.manova", |c, _| {
                object([
                    ("responses", names(c, ["acidity", "aroma", "sweetness", "body", "bitterness", "aftertaste"])),
                    ("factors", names(c, ["roast"])),
                ])
            }),
            MANOVA,
            step("stat.multivariate.factor", |c, _| {
                object([
                    ("columns", names(c, ["acidity", "aroma", "sweetness", "body", "bitterness", "aftertaste"])),
                    ("factors", number(2.0)),
                    ("sort", Js::Bool(true)),
                ])
            }),
            FACTOR_ANALYSIS,
            step("stat.multivariate.discriminant", |c, _| {
                object([("groups", text(c("roast"))), ("predictors", names(c, ["ph", "colour", "solids"]))])
            }),
            DISCRIMINANT,
            step("stat.multivariate.correspondence", |c, _| {
                object([
                    ("rowVariable", text(c("complaint"))),
                    ("columnVariable", text(c("channel"))),
                    ("frequencies", text(c("complaints"))),
                ])
            }),
            CORRESPONDENCE,
            // P11: the Dickey-Fuller test and ARIMA.
            step("stat.time-series.dickey-fuller", |c, _| object([("column", text(c("sales")))])),
            step("stat.time-series.dickey-fuller", |c, _| object([("column", text(c("sales"))), ("terms", text("trend"))])),
            DICKEY_FULLER,
            step("stat.time-series.best-arima", |c, _| {
                object([
                    ("column", text(c("sales"))),
                    ("seasonalDifference", number(1.0)),
                    ("period", number(12.0)),
                    ("mostSeasonalAr", number(1.0)),
                    ("mostSeasonalMa", number(1.0)),
                    ("mostTerms", number(4.0)),
                    ("forecasts", number(12.0)),
                ])
            }),
            BEST_ARIMA,
            step("stat.time-series.arima", |c, _| {
                object([("column", text(c("exhaust"))), ("ar", number(1.0)), ("constant", Js::Bool(true)), ("forecasts", number(5.0))])
            }),
            ARIMA,
            CONCLUSION,
        ],
    }
}

const INTRO: ExampleItem = note(
    "A small roastery sells bags of coffee online and to cafés. Its owner wants to plan the green beans to buy and the roasting shifts for the coming year, so the analyst looks at five years of monthly sales (Month and Bags sold) with what each month spent on promotion (Promotion), at the roaster’s exhaust temperature read every minute through one batch (Exhaust), at a tasting panel’s scores of 18 coffees on six attributes from 0 to 10 (Coffee, Acidity to Aftertaste), and at 40 answers to a customer survey, each statement scored from 1 (disagree) to 5 (agree). Each note follows the result it explains.",
    "Una tostaduría pequeña vende bolsas de café en línea y a cafeterías. Su dueña quiere planear el café verde que comprará y los turnos de tostado del próximo año, así que el analista revisa cinco años de ventas mensuales (Mes y Bolsas vendidas) con lo que cada mes gastó en promoción (Promoción), la temperatura de salida del tostador leída cada minuto durante una tanda (Salida), las calificaciones de un panel de cata a 18 cafés en seis atributos de 0 a 10 (Café, de Acidez a Retrogusto) y 40 respuestas a una encuesta de clientes, cada afirmación calificada de 1 (en desacuerdo) a 5 (de acuerdo). Cada nota va después del resultado que explica.",
);

const TIME_SERIES: ExampleItem = note(
    "The time series plot (Graph › Time series plot) shows the two things a plan has to account for: sales climb year after year, and every year they peak in November and December, the holiday gifts, and dip in June and July.",
    "La gráfica de series de tiempo (Gráfica › Gráfica de series de tiempo) muestra las dos cosas que un plan tiene que tomar en cuenta: las ventas suben año con año, y cada año tienen su pico en noviembre y diciembre, por los regalos de fin de año, y bajan en junio y julio.",
);

// P9: trend analysis and decomposition.
const TREND: ExampleItem = note(
    "The trend analysis (Stat › Time Series › Trend analysis) fits exponential growth, since each year’s sales are up on the year before by about the same share rather than the same number of bags (the S-curve finds no level for them to settle toward): ŷₜ = 1201.45·1.01208ᵗ, about 1.2% more each month. Carried 12 months forward it gives 2499.68 bags for the first month after the data and 2852.74 for the twelfth. Its MAPE of 11.2442% and MAD of 218.647 bags are large because one smooth curve cannot follow the holiday peak, which the plot shows as the same misses every year.",
    "El análisis de tendencia (Estadísticas › Series de tiempo › Análisis de tendencia) ajusta un crecimiento exponencial, pues las ventas de cada año superan a las del anterior en una proporción parecida más que en el mismo número de bolsas (la curva S no encuentra un nivel hacia el cual se asienten): ŷₜ = 1201.45·1.01208ᵗ, cerca de 1.2% más cada mes. Prolongada 12 meses da 2499.68 bolsas para el primer mes después de los datos y 2852.74 para el duodécimo. Su MAPE de 11.2442% y su MAD de 218.647 bolsas son grandes porque una sola curva suave no puede seguir el pico de fin de año, que la gráfica muestra como las mismas fallas cada año.",
);

const DECOMPOSITION: ExampleItem = note(
    "The multiplicative decomposition (Stat › Time Series › Decomposition) with a season of 12 months separates that peak: December’s seasonal index is 1.44799, so December’s sales run that many times the trend, November’s 1.1692 and October’s 1.10954, while August’s 0.873887 is the lowest. With the seasons taken out the trend is 1201.32 + 18.4475·t bags. Trend and seasons together miss by a MAD of 55.7302 bags and a MAPE of 3.19771%, against 218.647 and 11.2442% for the trend alone, and forecast 2103.64 bags for the next January and 3662.75 for the next December.",
    "La descomposición multiplicativa (Estadísticas › Series de tiempo › Descomposición) con una estación de 12 meses separa ese pico: el índice estacional de diciembre es 1.44799, así que las ventas de diciembre son esas veces la tendencia, el de noviembre 1.1692 y el de octubre 1.10954, mientras que el de agosto, 0.873887, es el más bajo. Quitadas las estaciones, la tendencia es 1201.32 + 18.4475·t bolsas. Tendencia y estaciones juntas fallan por un MAD de 55.7302 bolsas y un MAPE de 3.19771%, frente a 218.647 y 11.2442% de la tendencia sola, y pronostican 2103.64 bolsas para el próximo enero y 3662.75 para el próximo diciembre.",
);
// P9: cluster observations and cluster variables.
const CLUSTER_OBSERVATIONS: ExampleItem = note(
    "Cluster observations (Stat › Multivariate › Cluster observations) groups the 18 coffees by all six scores at once, each score standardized so none counts more for its scale, with Ward’s linkage on squared Euclidean distances. Cut into 3 clusters, they are six coffees each, K01 to K06, K07 to K12 and K13 to K18, and the cut is clear: the last join inside a cluster comes at a distance of 5.76203, while joining two of them takes 59.9637. The cluster means in the data’s units tell the clusters apart: the first scores high on acidity (7.70), aroma (7.28) and sweetness (7.37) and low on body (4.43) and bitterness (4.48); the second the other way round, body 7.10, bitterness 7.57 and aftertaste 7.00; the third sits low on nearly everything, acidity 4.65 and aroma 4.72.",
    "Conglomerado de observaciones (Estadísticas › Multivariado › Conglomerado de observaciones) agrupa los 18 cafés por las seis calificaciones a la vez, cada una estandarizada para que ninguna cuente más por su escala, con el enlace de Ward sobre distancias euclidianas al cuadrado. Cortados en 3 conglomerados, quedan seis cafés en cada uno, K01 a K06, K07 a K12 y K13 a K18, y el corte es claro: la última unión dentro de un conglomerado llega a una distancia de 5.76203, mientras que unir dos de ellos requiere 59.9637. Las medias de los conglomerados en las unidades de los datos los distinguen: el primero califica alto en acidez (7.70), aroma (7.28) y dulzor (7.37) y bajo en cuerpo (4.43) y amargor (4.48); el segundo al revés, cuerpo 7.10, amargor 7.57 y retrogusto 7.00; el tercero queda bajo en casi todo, acidez 4.65 y aroma 4.72.",
);

const CLUSTER_VARIABLES: ExampleItem = note(
    "Cluster variables (Stat › Multivariate › Cluster variables) asks which of the six scores say the same thing, with 1 − r as the distance and average linkage. Acidity and sweetness join first (r = 0.944456, similarity 97.2228), then body and bitterness (similarity 95.8955), and aroma joins acidity and sweetness; cut into 3 clusters, the panel is really scoring a bright side (acidity, aroma, sweetness), a heavy side (body, bitterness) and aftertaste on its own.",
    "Conglomerado de variables (Estadísticas › Multivariado › Conglomerado de variables) pregunta cuáles de las seis calificaciones dicen lo mismo, con 1 − r como distancia y el enlace promedio. Acidez y dulzor se unen primero (r = 0.944456, similitud 97.2228), luego cuerpo y amargor (similitud 95.8955), y el aroma se une a acidez y dulzor; cortado en 3 conglomerados, el panel en realidad califica un lado brillante (acidez, aroma, dulzor), un lado pesado (cuerpo, amargor) y el retrogusto por separado.",
);
// P9: the correlograms.
const AUTOCORRELATION: ExampleItem = note(
    "Before charting the roaster’s exhaust temperature, the analyst checks whether its minute-by-minute readings are independent (Stat › Time Series › Autocorrelation). They are not: each reading moves with the one a minute before (0.7478) and the link fades over the next minutes (0.5473, 0.4835, 0.3741), the first four lags past their limits, and Ljung and Box’s test over 30 lags gives 279.19 with p below 0.001. An individuals chart of these readings would draw its limits too tight and raise false alarms.",
    "Antes de graficar la temperatura de salida del tostador, el analista revisa si sus lecturas minuto a minuto son independientes (Estadísticas › Series de tiempo › Autocorrelación). No lo son: cada lectura se mueve con la del minuto anterior (0.7478) y el vínculo se desvanece en los minutos siguientes (0.5473, 0.4835, 0.3741), los primeros cuatro rezagos fuera de sus límites, y la prueba de Ljung y Box sobre 30 rezagos da 279.19 con p menor que 0.001. Una gráfica de individuales de estas lecturas trazaría sus límites demasiado juntos y daría falsas alarmas.",
);

const PARTIAL_AUTOCORRELATION: ExampleItem = note(
    "The partial autocorrelation (Stat › Time Series › Partial autocorrelation) says how far back the roaster remembers: once the minute before is counted, the minute before that adds almost nothing (0.7478, then −0.0271), the signature of a first-order autoregressive process, the heat of the drum carried from one minute to the next. Lag 3 just crosses its line (0.1892 against ±0.1808), which one lag in 30 can do by chance.",
    "La autocorrelación parcial (Estadísticas › Series de tiempo › Autocorrelación parcial) dice qué tan atrás recuerda el tostador: una vez contado el minuto anterior, el de antes casi no agrega nada (0.7478, luego −0.0271), la firma de un proceso autorregresivo de primer orden, el calor del tambor que pasa de un minuto al siguiente. El rezago 3 apenas cruza su línea (0.1892 contra ±0.1808), lo que un rezago de cada 30 puede hacer por azar.",
);

const CROSS_CORRELATION: ExampleItem = note(
    "Does promotion move sales, and how soon (Stat › Time Series › Cross correlation)? On the raw months the answer hides: the largest cross correlation, 0.2493 at lag −1, stays inside the limits of ±0.2582, because the yearly climb and the holiday peak swamp everything else. Taking each month against the same month a year before (Differences at lag 12) leaves 48 changes, and the second run shows the link plainly: 0.8205 at lag −1, far past ±0.2887. A negative lag means the first series, Promotion, leads: what is spent one month shows up in the next month’s bags.",
    "¿La promoción mueve las ventas, y qué tan pronto (Estadísticas › Series de tiempo › Correlación cruzada)? En los meses tal cual la respuesta se esconde: la mayor correlación cruzada, 0.2493 en el rezago −1, queda dentro de los límites de ±0.2582, porque la subida anual y el pico de fin de año tapan todo lo demás. Tomar cada mes contra el mismo mes del año anterior (Diferencias en el rezago 12) deja 48 cambios, y la segunda corrida muestra el vínculo con claridad: 0.8205 en el rezago −1, muy por fuera de ±0.2887. Un rezago negativo indica que la primera serie, Promoción, se adelanta: lo que se gasta un mes se nota en las bolsas del mes siguiente.",
);
// P9: principal components and item analysis.
const PRINCIPAL_COMPONENTS: ExampleItem = note(
    "Principal components (Stat › Multivariate › Principal components) sum the panel’s six scores up in two: the first two components carry 0.954 of the spread between the 18 coffees, and only their eigenvalues, 3.52727 and 2.19866, pass Kaiser’s line at 1. The first is brightness: it rises with acidity (0.506), sweetness (0.495) and aroma (0.378) and falls with body (-0.428) and bitterness (-0.412), so the bright coffees K01 to K06 score above 0 on it and K07 to K18 below. The second rises with every attribute, most with aftertaste (0.651): the richness of the cup, high for K07 and K10 and low for K14 and K17. The roaster can place a new coffee on these two scales instead of six.",
    "Los componentes principales (Estadísticas › Multivariado › Componentes principales) resumen en dos las seis calificaciones del panel: los dos primeros componentes llevan 0.954 de la dispersión entre los 18 cafés, y solo sus valores propios, 3.52727 y 2.19866, pasan la línea de Kaiser en 1. El primero es el brillo: sube con la acidez (0.506), el dulzor (0.495) y el aroma (0.378) y baja con el cuerpo (-0.428) y el amargor (-0.412), así que los cafés brillantes K01 a K06 puntúan por encima de 0 en él y K07 a K18 por debajo. El segundo sube con todos los atributos, sobre todo con el retrogusto (0.651): la riqueza de la taza, alta en K07 y K10 y baja en K14 y K17. El tostador puede ubicar un café nuevo en estas dos escalas en lugar de seis.",
);

const ITEM_ANALYSIS: ExampleItem = note(
    "Item analysis (Stat › Multivariate › Item analysis) asks whether the six survey statements can be added up into one satisfaction score. Cronbach’s alpha is 0.7097, just past the usual 0.7, but Packaging drags it down: its answers barely follow the other five (an item-adjusted total correlation of 0.0929), and leaving it out raises alpha to 0.7835. Packaging measures something else; the roastery should report it on its own and add up the other five.",
    "El análisis de ítems (Estadísticas › Multivariado › Análisis de ítems) pregunta si las seis afirmaciones de la encuesta se pueden sumar en una sola puntuación de satisfacción. El alfa de Cronbach es 0.7097, apenas por encima del 0.7 habitual, pero Empaque lo arrastra hacia abajo: sus respuestas casi no siguen a las otras cinco (una correlación ítem-total ajustado de 0.0929), y omitirla sube el alfa a 0.7835. Empaque mide otra cosa; la tostaduría debería reportarlo por separado y sumar las otras cinco.",
);
// P9: moving average, single and double exponential smoothing.
const SINGLE_EXPONENTIAL: ExampleItem = note(
    "Single exponential smoothing (Stat › Time Series › Single exponential smoothing) follows the exhaust temperature minute by minute. The weight that forecasts the past best is 0.775: each reading moves the smoothed level about three quarters of the way to itself, since the temperature wanders through the batch rather than scattering about one level. One minute ahead the forecasts miss by 1.15 °C on average, and the next five minutes are forecast at 213.31 °C, between 210.50 and 216.12 °C about 95 times in 100.",
    "La suavización exponencial simple (Estadísticas › Series de tiempo › Suavización exponencial simple) sigue la temperatura de salida minuto a minuto. La ponderación que mejor pronostica el pasado es 0.775: cada lectura mueve el nivel suavizado cerca de tres cuartas partes del camino hacia sí misma, porque la temperatura se desplaza a lo largo de la tanda en vez de dispersarse alrededor de un nivel. Un minuto adelante los pronósticos fallan por 1.15 °C en promedio, y los siguientes cinco minutos se pronostican en 213.31 °C, entre 210.50 y 216.12 °C cerca de 95 veces de cada 100.",
);

const MOVING_AVERAGE: ExampleItem = note(
    "A moving average of length 12 (Stat › Time Series › Moving average) averages each month with the 11 before it, so the holiday peak and the summer dip cancel out and the yearly level is left: 1,348 bags a month by the end of the first year, then 1,541, 1,720, 2,023 and 2,224, a climb of roughly two hundred bags a year. As a forecast it is poor: it misses by 218 bags a month on average, 9.84% of the sales, and it forecasts the same 2,224 bags for every month of the coming year, below a series that is still climbing and blind to its peak.",
    "Un promedio móvil de longitud 12 (Estadísticas › Series de tiempo › Promedio móvil) promedia cada mes con los 11 anteriores, así que el pico de fin de año y la baja de verano se cancelan y queda el nivel anual: 1,348 bolsas al mes al final del primer año, luego 1,541, 1,720, 2,023 y 2,224, una subida de unas doscientas bolsas por año. Como pronóstico es pobre: falla por 218 bolsas al mes en promedio, el 9.84% de las ventas, y pronostica las mismas 2,224 bolsas para cada mes del año que viene, por debajo de una serie que sigue subiendo y sin ver su pico.",
);

const DOUBLE_EXPONENTIAL: ExampleItem = note(
    "Double exponential smoothing (Stat › Time Series › Double exponential smoothing) adds a slope. Its best weights, 0.71 for the level and 0.0124 for the trend, let the level follow each month, so it ends on the December peak with a slope of 18.7 bags a month: it forecasts 3,279 bags for next January, climbing to 3,484 by December, when no January has sold more than 1,881. Its misses, 220 bags on average and 11.7% of the sales, are no smaller than the moving average's, since neither method knows that sales peak every November and December; Winters' method, which carries that seasonal pattern along with the level and the slope, is the one to forecast this series with.",
    "La suavización exponencial doble (Estadísticas › Series de tiempo › Suavización exponencial doble) agrega una pendiente. Sus mejores ponderaciones, 0.71 para el nivel y 0.0124 para la tendencia, dejan que el nivel siga cada mes, así que termina en el pico de diciembre con una pendiente de 18.7 bolsas al mes: pronostica 3,279 bolsas para el próximo enero, subiendo a 3,484 para diciembre, cuando ningún enero ha vendido más de 1,881. Sus errores, 220 bolsas en promedio y el 11.7% de las ventas, no son menores que los del promedio móvil, porque ningún método sabe que las ventas tienen su pico cada noviembre y diciembre; el método de Winters, que lleva ese patrón estacional junto con el nivel y la pendiente, es el indicado para pronosticar esta serie.",
);

// P9: Winters' method.
const WINTERS: ExampleItem = note(
    "Winters' method (Stat › Time Series › Winters' method) follows the level, the trend and the yearly pattern together: multiplicative, since the holiday peak grows as sales grow, with a seasonal length of 12, the default weights of 0.2 and 12 forecasts. Each month's guess made a month ahead missed by 4.79% on average (MAD 77.55 bags). By December 2026 the level stands at 2350 bags a month and rises by 21.4 bags a month, and December sells at about 144% of the level. For 2027 it forecasts about 29,800 bags in all, and for December 2027 (period 72) 3,762 bags, with 95% prediction limits from 3,511 to 4,013: the roastery should be ready to roast that much in its busiest month. The limits hold only while next year keeps the pattern of the last five.",
    "El método de Winters (Estadísticas › Series de tiempo › Método de Winters) sigue juntos el nivel, la tendencia y el patrón anual: multiplicativo, porque el pico de fin de año crece cuando crecen las ventas, con una longitud estacional de 12, las ponderaciones por omisión de 0.2 y 12 pronósticos. Cada adivinanza de un mes hecha un mes antes falló en promedio por el 4.79% (MAD 77.55 bolsas). En diciembre de 2026 el nivel está en 2350 bolsas al mes y sube 21.4 bolsas por mes, y diciembre vende cerca del 144% del nivel. Para 2027 pronostica unas 29,800 bolsas en total, y para diciembre de 2027 (periodo 72) 3,762 bolsas, con límites de predicción del 95% de 3,511 a 4,013: la tostaduría debería estar lista para tostar esa cantidad en su mes de más trabajo. Los límites valen solo mientras el próximo año mantenga el patrón de los últimos cinco.",
);

// P11: the Dickey-Fuller test and ARIMA.
const DICKEY_FULLER: ExampleItem = note(
    "Before modeling the sales by their own past, the analyst asks whether they always come back or wander with no home (Stat › Time Series › Augmented Dickey-Fuller test). Against one constant level the test finds no sign that they do, τ = −1.751 against a 5% critical value of −2.912 (p = 0.405), and no wonder: sales climb. Allowed a straight trend to come back to, they do, τ = −5.162 against −3.504, with p below 0.001: after a good or a bad month, sales return to their steady climb. So the model needs no difference from month to month; comparing each month with the same month a year before, plus a constant for the climb, is enough.",
    "Antes de modelar las ventas por su propio pasado, el analista pregunta si siempre regresan o deambulan sin hogar (Estadísticas › Series de tiempo › Prueba de Dickey-Fuller aumentada). Contra un nivel constante la prueba no encuentra señal de que regresen, τ = −1.751 contra un valor crítico al 5% de −2.912 (p = 0.405), y no sorprende: las ventas suben. Si se les permite una tendencia recta a la cual volver, sí regresan, τ = −5.162 contra −3.504, con p menor que 0.001: después de un mes bueno o malo, las ventas vuelven a su subida constante. Así que el modelo no necesita una diferencia de un mes a otro; basta comparar cada mes con el mismo mes del año anterior, más una constante para la subida.",
);

const BEST_ARIMA: ExampleItem = note(
    "Forecast with the best ARIMA (Stat › Time Series › Forecast with best ARIMA) tries 31 models on those yearly changes and keeps the one with the smallest AICc, 595.98: a constant, a climb of about 221.5 bags from each month to the same month a year later, and one seasonal term, −0.25, which gives back a quarter of an unusual month’s jump a year later. The data barely ask for that term (p = 0.091), and other models come almost as close, so the climb and the season are the finding, not the exact form. It forecasts 3,717 bags for December 2027 (period 72), between 3,494 and 3,940 about 95 times in 100, where Winters’ method gave 3,762: two methods built differently agree within about 50 bags. The Ljung-Box test finds nothing left over in the errors (p = 0.405 at lag 12).",
    "El pronóstico con el mejor ARIMA (Estadísticas › Series de tiempo › Pronóstico con el mejor ARIMA) prueba 31 modelos sobre esos cambios anuales y conserva el de menor AICc, 595.98: una constante, una subida de unas 221.5 bolsas de cada mes al mismo mes del año siguiente, y un término estacional, −0.25, que devuelve un año después la cuarta parte del salto de un mes fuera de lo común. Los datos apenas piden ese término (p = 0.091) y otros modelos quedan casi igual de cerca, así que el hallazgo son la subida y la estación, no la forma exacta. Pronostica 3,717 bolsas para diciembre de 2027 (periodo 72), entre 3,494 y 3,940 cerca de 95 veces de cada 100, donde el método de Winters dio 3,762: dos métodos construidos de forma distinta coinciden con unas 50 bolsas de diferencia. La prueba de Ljung-Box no encuentra nada pendiente en los errores (p = 0.405 en el rezago 12).",
);

const ARIMA: ExampleItem = note(
    "The partial autocorrelation said the roaster remembers one minute; ARIMA (Stat › Time Series › ARIMA) with one autoregressive term puts a number on it. Each minute keeps 0.747 of how far the minute before was from the long-run mean, 215.21 °C (p below 0.001), and adds a fresh shock with a standard deviation of 1.395 °C. One term is enough: the Ljung-Box test finds no pattern left in the errors (p = 0.391 at lag 12). The next five minutes are forecast to climb back from 213.78 toward the mean, 214.77 °C by the fifth, where single exponential smoothing held them flat at 213.31. The errors of this model, one independent shock a minute, are what a control chart should watch.",
    "La autocorrelación parcial dijo que el tostador recuerda un minuto; ARIMA (Estadísticas › Series de tiempo › ARIMA) con un término autorregresivo le pone número. Cada minuto conserva 0.747 de lo que el minuto anterior se alejaba de la media de largo plazo, 215.21 °C (p menor que 0.001), y agrega un choque nuevo con una desviación estándar de 1.395 °C. Un término basta: la prueba de Ljung-Box no encuentra un patrón pendiente en los errores (p = 0.391 en el rezago 12). Los siguientes cinco minutos se pronostican subiendo de 213.78 hacia la media, 214.77 °C en el quinto, donde la suavización exponencial simple los dejaba fijos en 213.31. Los errores de este modelo, un choque independiente por minuto, son lo que una gráfica de control debería vigilar.",
);

const CONCLUSION: ExampleItem = note(
    "Conclusion: for next year’s plan, Winters’ method is the forecast to use, since it follows both the yearly climb and the holiday peak that the trend line, the moving average and double smoothing each miss in part; buy green beans and book roasting shifts for a December of about 3,762 bags. Promotion pays a month later, so campaigns belong in the month before a peak. The roaster’s exhaust temperature remembers only its last minute, so a control chart of it needs a model of that memory first. The 18 coffees fall into three styles that the panel tastes along two directions, brightness and richness, and the survey holds together once the packaging statement, which measures something else, is left out.",
    "Conclusión: para el plan del próximo año, el método de Winters es el pronóstico que conviene usar, pues sigue a la vez el ascenso anual y el pico de fin de año que la recta de tendencia, el promedio móvil y la suavización doble pierden cada uno en parte; hay que comprar café verde y reservar turnos de tostado para un diciembre de unas 3,762 bolsas. La promoción rinde un mes después, así que las campañas van en el mes anterior a un pico. La temperatura de salida del tostador solo recuerda su último minuto, así que una gráfica de control de ella necesita primero un modelo de esa memoria. Los 18 cafés forman tres estilos que el panel prueba en dos direcciones, brillo y riqueza, y la encuesta se sostiene una vez que se deja fuera la afirmación del empaque, que mide otra cosa.",
);
// P11: MANOVA, factor analysis, discriminant analysis and correspondence analysis.
const MANOVA: ExampleItem = note(
    "The 18 coffees were roasted three ways, light, dark and decaf, in the order the clusters found them. MANOVA (Stat › ANOVA › MANOVA) asks one question of the six scores together: does the roast change the cup? It does: Wilks’ lambda is 0.00722, F = 17.95 on 12 and 20 degrees of freedom, with p below 0.001, and the other three statistics agree. Most of the separation, 86.3%, lies along a single mix of the scores, which sets aroma and aftertaste against acidity, body and bitterness. Every roast differs from the other two once Bonferroni’s adjustment allows for the three comparisons; dark and decaf are the closest pair, with an adjusted p-value of 0.006.",
    "Los 18 cafés se tostaron de tres maneras, claro, oscuro y descafeinado, en el orden en que los encontraron los conglomerados. El MANOVA (Estadísticas › ANOVA › MANOVA) hace una sola pregunta a las seis calificaciones juntas: ¿el tueste cambia la taza? Sí: la lambda de Wilks es 0.00722, F = 17.95 con 12 y 20 grados de libertad y p menor que 0.001, y los otros tres estadísticos coinciden. La mayor parte de la separación, el 86.3%, está en una sola mezcla de las calificaciones, que contrapone aroma y retrogusto a acidez, cuerpo y amargor. Cada tueste difiere de los otros dos aun con el ajuste de Bonferroni por las tres comparaciones; oscuro y descafeinado son el par más cercano, con un valor p ajustado de 0.006.",
);
const FACTOR_ANALYSIS: ExampleItem = note(
    "Factor analysis (Stat › Multivariate › Factor analysis) looks for the hidden causes behind the six scores. Two factors carry 95.4% of the variance, as the two principal components did, but a varimax rotation turns them until each score belongs mostly to one. The first gathers aroma (0.964), sweetness (0.940) and acidity (0.939): how bright the coffee is. The second gathers bitterness (0.916), body (0.910) and aftertaste (0.868): how heavy it is. Aftertaste leans on the first too (0.438), so it belongs wholly to neither. With only 18 coffees this is a first look; a season’s tastings would tell whether the two factors hold.",
    "El análisis factorial (Estadísticas › Multivariado › Análisis factorial) busca las causas ocultas detrás de las seis calificaciones. Dos factores llevan el 95.4% de la varianza, igual que los dos componentes principales, pero una rotación varimax los gira hasta que cada calificación pertenece sobre todo a uno. El primero reúne aroma (0.964), dulzor (0.940) y acidez (0.939): qué tan brillante es el café. El segundo reúne amargor (0.916), cuerpo (0.910) y retrogusto (0.868): qué tan pesado es. El retrogusto también se apoya en el primero (0.438), así que no pertenece por completo a ninguno. Con solo 18 cafés esto es un primer vistazo; las catas de una temporada dirían si los dos factores se sostienen.",
);
const DISCRIMINANT: ExampleItem = note(
    "A bag has lost its label. Can three quick lab readings, the brew’s pH, the ground coffee’s color and the dissolved solids, tell how it was roasted without calling the panel? Discriminant analysis (Stat › Multivariate › Discriminant analysis) learns from the 18 labelled coffees and puts 17 of them back in their own roast; with each one judged by a rule built without it, 16 are right (88.9%), the figure to trust. The color of the grounds counts most. The bag, row 19 with its roast left empty, is put with the decafs, with probability 0.935. That is good enough to shelve it, not to print “decaffeinated” on it: a customer who avoids caffeine needs a caffeine test.",
    "Una bolsa perdió su etiqueta. ¿Pueden tres lecturas rápidas de laboratorio, el pH de la infusión, el color del café molido y los sólidos disueltos, decir cómo se tostó sin llamar al panel? El análisis discriminante (Estadísticas › Multivariado › Análisis discriminante) aprende de los 18 cafés etiquetados y devuelve 17 a su propio tueste; juzgado cada uno con una regla construida sin él, 16 son correctos (88.9%), la cifra en la que conviene confiar. El color del café molido es lo que más cuenta. La bolsa, la fila 19 con el tueste vacío, queda con los descafeinados, con probabilidad 0.935. Basta para guardarla en su estante, no para imprimirle “descafeinado”: un cliente que evita la cafeína necesita una prueba de cafeína.",
);
const CORRESPONDENCE: ExampleItem = note(
    "A year of complaints, 315 of them, by what was wrong and where the bag was bought. Correspondence analysis (Stat › Multivariate › Correspondence analysis) first checks that the two go together, and they do (chi-square 110.44 on 12 degrees of freedom, p below 0.001), then draws them on a map that shows 99.3% of the pattern. The supermarkets stand far out on one side with stale taste (38 complaints, where 19.7 would be expected if channel made no difference) and wrong prices; late deliveries sit on the other side with subscriptions and the web shop; and wrong grinds go with the cafés (25 against 11.2). Three problems, then, for three people: shelf time in the supermarkets, the carrier, and the grinder settings on the cafés’ orders.",
    "Un año de quejas, 315 en total, según qué estuvo mal y dónde se compró la bolsa. El análisis de correspondencia (Estadísticas › Multivariado › Análisis de correspondencia) primero revisa que las dos cosas vayan juntas, y así es (chi-cuadrada de 110.44 con 12 grados de libertad, p menor que 0.001), y luego las dibuja en un mapa que muestra el 99.3% del patrón. Los supermercados quedan lejos hacia un lado con el sabor rancio (38 quejas, donde se esperarían 19.7 si el canal no importara) y los precios equivocados; las entregas tardías quedan del otro lado con las suscripciones y la tienda web; y las moliendas equivocadas van con las cafeterías (25 contra 11.2). Son entonces tres problemas para tres personas: el tiempo en el estante de los supermercados, el transportista y el ajuste del molino en los pedidos de las cafeterías.",
);

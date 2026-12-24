//! Example 7: a coffee roastery's demand and taste. Five years of monthly sales with the
//! promotion spend beside them, the roaster's exhaust temperature minute by minute, a tasting
//! panel's scores of 18 coffees on six attributes, and 40 answers to a customer survey: the data of
//! P9's time series and multivariate commands.

use statlab_data::worksheet::{CellValue, ColumnType, Value};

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

pub fn coffee_roastery() -> Example {
    Example {
        id: "coffee-roastery",
        file: named("coffee-roastery", "tostaduria-de-cafe"),
        title: named("A coffee roastery’s demand and taste", "Demanda y sabor en una tostaduría de café"),
        summary: named(
            "How fast is demand for a small roastery’s coffee growing, how strong is its holiday peak, and what will the next year bring? Five years of monthly sales, the promotion spend beside them, the roaster’s exhaust temperature minute by minute, a tasting panel’s scores of 18 coffees and 40 answers to a customer survey.",
            "¿Qué tan rápido crece la demanda del café de una tostaduría pequeña, qué tan fuerte es su pico de fin de año y qué traerá el próximo año? Cinco años de ventas mensuales, el gasto en promoción junto a ellas, la temperatura de salida del tostador minuto a minuto, las calificaciones de un panel de cata a 18 cafés y 40 respuestas a una encuesta de clientes.",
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
        ],
        givens: &[],
        items: vec![
            INTRO,
            step("graph.time-series", |c, _| object([("columns", names(c, ["sales"])), ("stamp", text(c("month")))])),
            TIME_SERIES,
            // P9: moving average, single and double exponential smoothing.
            step("stat.time-series.single-exponential", |c, _| object([("column", text(c("exhaust"))), ("forecasts", number(5.0))])),
            SINGLE_EXPONENTIAL,
            step("stat.time-series.moving-average", |c, _| {
                object([("column", text(c("sales"))), ("length", number(12.0)), ("forecasts", number(12.0))])
            }),
            MOVING_AVERAGE,
            step("stat.time-series.double-exponential", |c, _| object([("column", text(c("sales"))), ("forecasts", number(12.0))])),
            DOUBLE_EXPONENTIAL,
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

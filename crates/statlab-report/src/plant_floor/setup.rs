//! What the engineer typed into the setup, read as a station, and a station written back into the
//! same fields to be changed.

use statlab_data::format::format_number;
use statlab_data::js;
use statlab_data::parse::parse_number;
use statlab_data::plant_floor::{
    Columns, EntryField, Limits, LimitsFrom, MOST_CHOICES, MOST_FIELDS, MOST_POINTS, MOST_SUBGROUP, Station, USUAL_TESTS, zones_set,
};
use statlab_data::regional::Regional;

use crate::i18n::{Lang, Localized, plant_floor as pf};

/// The setup's fields as they are typed.
#[derive(Clone, Debug, PartialEq)]
pub struct Draft {
    pub measure: String,
    pub unit: String,
    pub chart: String,
    pub size: String,
    pub lsl: String,
    pub usl: String,
    pub target: String,
    pub decimals: Option<usize>,
    pub from: LimitsFrom,
    pub mean: String,
    pub sigma: String,
    pub points: String,
    pub tests: Vec<u8>,
    /// One field a line, "Name: choice, choice"; one cause and one action a line.
    pub fields: String,
    pub causes: String,
    pub actions: String,
}

/// A field that holds something the station cannot use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Measure,
    Size,
    Lsl,
    Usl,
    Target,
    Mean,
    Sigma,
    Points,
    Fields,
}

/// The first thing to correct, and why.
pub type Problem = (Field, Localized);

fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.split(['\n', '\r']).map(js::trim).filter(|line| !line.is_empty())
}

/// Texts without the repeated ones, as many as a station keeps.
fn list<'a>(texts: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut list: Vec<String> = Vec::new();
    for text in texts.map(js::trim).filter(|text| !text.is_empty()) {
        if !list.iter().any(|other| other == text) {
            list.push(text.to_owned());
        }
    }
    list.truncate(MOST_CHOICES);
    list
}

/// The extra fields: "Operator: Ana, Luis" to pick from, "Lot" to type.
fn read_fields(text: &str) -> Result<Vec<EntryField>, Problem> {
    let mut fields: Vec<EntryField> = Vec::new();
    for line in lines(text) {
        let (name, choices) = line.split_once(':').unwrap_or((line, ""));
        let name = js::trim(name).to_owned();
        if name.is_empty() || fields.iter().any(|field| field.name.to_lowercase() == name.to_lowercase()) {
            return Err((Field::Fields, pf::badFieldNames));
        }
        fields.push(EntryField { name, choices: list(choices.split([',', ';'])) });
    }
    if fields.len() > MOST_FIELDS { Err((Field::Fields, pf::badFieldCount)) } else { Ok(fields) }
}

/// The tests a chart can run: all eight on readings and averages, the first four on counts.
pub fn tests_of(chart: &str) -> &'static [u8] {
    match chart {
        "p" | "np" | "c" | "u" => &[1, 2, 3, 4],
        _ => &[1, 2, 3, 4, 5, 6, 7, 8],
    }
}

/// The station the setup describes, its columns still to be made and its limits only when they were
/// given; or what to correct first.
pub fn station(draft: &Draft, regional: Regional) -> Result<Station, Problem> {
    let read = |text: &str| parse_number(js::trim(text), regional.decimal);
    // A blank field is none; one that cannot be read is a problem.
    let optional = |field: Field, text: &str| match js::trim(text) {
        "" => Ok(None),
        text => read(text).map(Some).ok_or((field, pf::badNumber)),
    };
    let measure = js::trim(&draft.measure).to_owned();
    if measure.is_empty() {
        return Err((Field::Measure, pf::badMeasure));
    }
    let mut station = Station {
        measure,
        unit: js::trim(&draft.unit).to_owned(),
        chart: draft.chart.clone(),
        size: 1.0,
        lsl: None,
        usl: None,
        target: None,
        tests: draft.tests.iter().copied().filter(|test| tests_of(&draft.chart).contains(test)).collect(),
        decimals: None,
        fields: read_fields(&draft.fields)?,
        causes: list(lines(&draft.causes)),
        actions: list(lines(&draft.actions)),
        from: draft.from,
        points: 20,
        limits: None,
        columns: Columns::default(),
        start: 0,
        judged: 0,
        running: true,
        waiting: vec![],
    };
    if matches!(station.chart.as_str(), "xbar-r" | "xbar-s") {
        station.size = read(&draft.size)
            .filter(|size| size.fract() == 0.0 && (2.0..=MOST_SUBGROUP as f64).contains(size))
            .ok_or((Field::Size, pf::badSubgroup))?;
    } else if station.sized() {
        let whole = station.chart != "u";
        station.size = read(&draft.size)
            .filter(|&size| size > 0.0 && (!whole || size.fract() == 0.0))
            .ok_or((Field::Size, if whole { pf::badInspected } else { pf::badUnits }))?;
    }
    if !station.counts() {
        station.lsl = optional(Field::Lsl, &draft.lsl)?;
        station.usl = optional(Field::Usl, &draft.usl)?;
        station.decimals = draft.decimals;
        if station.lsl.zip(station.usl).is_some_and(|(lsl, usl)| lsl >= usl) {
            return Err((Field::Usl, pf::badOrder));
        }
    }
    if station.pre_control() {
        station.tests = Vec::new();
        station.from = LimitsFrom::Known;
        if station.lsl.is_some() != station.usl.is_some() {
            station.target = optional(Field::Target, &draft.target)?;
        }
        if station.lsl.is_none() && station.usl.is_none() {
            return Err((Field::Lsl, pf::badNoSpec));
        }
        return if zones_set(station.lsl, station.usl, station.target) { Ok(station) } else { Err((Field::Target, pf::badTarget)) };
    }
    match draft.from {
        LimitsFrom::Known => {
            let share = matches!(station.chart.as_str(), "p" | "np");
            let mean = read(&draft.mean).ok_or((Field::Mean, pf::badNumber))?;
            if station.counts() && (mean <= 0.0 || (share && mean >= 1.0)) {
                return Err((Field::Mean, if share { pf::badShare } else { pf::badRate }));
            }
            let sigma = if station.counts() {
                None
            } else {
                Some(read(&draft.sigma).filter(|&sigma| sigma > 0.0).ok_or((Field::Sigma, pf::badSigma))?)
            };
            station.limits = Some(Limits { mean, sigma, points: 0 });
        }
        LimitsFrom::Estimate => {
            station.points = read(&draft.points)
                .filter(|points| points.fract() == 0.0 && (2.0..=MOST_POINTS as f64).contains(points))
                .ok_or((Field::Points, pf::badPoints))? as usize;
        }
        LimitsFrom::Baseline => {}
    }
    Ok(station)
}

/// The setup as it opens for a new station.
pub fn usual(lang: Lang) -> Draft {
    Draft {
        measure: String::new(),
        unit: String::new(),
        chart: "i-mr".to_owned(),
        size: String::new(),
        lsl: String::new(),
        usl: String::new(),
        target: String::new(),
        decimals: None,
        from: LimitsFrom::Estimate,
        mean: String::new(),
        sigma: String::new(),
        points: "20".to_owned(),
        tests: USUAL_TESTS.to_vec(),
        fields: String::new(),
        causes: pf::usualCauses.get(lang).to_owned(),
        actions: pf::usualActions.get(lang).to_owned(),
    }
}

/// The setup of a station there already.
pub fn of(station: &Station, regional: Regional) -> Draft {
    let number = |value: Option<f64>| value.map(|value| format_number(value, regional)).unwrap_or_default();
    let field = |field: &EntryField| {
        if field.choices.is_empty() { field.name.clone() } else { format!("{}: {}", field.name, field.choices.join(", ")) }
    };
    Draft {
        measure: station.measure.clone(),
        unit: station.unit.clone(),
        chart: station.chart.clone(),
        size: if station.sized() || station.subgroup() > 1 { number(Some(station.size)) } else { String::new() },
        lsl: number(station.lsl),
        usl: number(station.usl),
        target: number(station.target),
        decimals: station.decimals,
        from: station.from,
        mean: number(station.limits.map(|limits| limits.mean)),
        sigma: number(station.limits.and_then(|limits| limits.sigma)),
        points: station.points.to_string(),
        tests: if station.pre_control() { USUAL_TESTS.to_vec() } else { station.tests.clone() },
        fields: station.fields.iter().map(field).collect::<Vec<_>>().join("\n"),
        causes: station.causes.join("\n"),
        actions: station.actions.join("\n"),
    }
}

/// Whether the limits of a station there already are still those of its new setup: the same chart of
/// samples of the same size, its limits asked for in the same way.
pub fn same_limits(before: &Station, now: &Station) -> bool {
    before.chart == now.chart
        && before.from == now.from
        && before.subgroup() == now.subgroup()
        && match now.from {
            LimitsFrom::Known => before.limits == now.limits,
            LimitsFrom::Estimate => before.points == now.points,
            LimitsFrom::Baseline => before.limits == now.limits,
        }
}

/// Whether the new setup would judge readings otherwise than before.
pub fn same_judgment(before: &Station, now: &Station) -> bool {
    let of = |station: &Station| (station.tests.clone(), station.lsl, station.usl, station.target);
    same_limits(before, now) && of(before) == of(now)
}

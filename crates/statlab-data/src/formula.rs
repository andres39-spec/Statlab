//! The Calc › Calculator formula language (v1's `formula.ts`), in the conventional
//! column-formula style, with Excel spellings accepted: C1 or 'Column name' (or a bare name
//! without spaces), "text", numbers with a decimal point, + - * / ^ (or **), & to join text,
//! = == <> != < <= > >=, AND OR NOT (or && || !), * for a missing value, and functions such as
//! MEAN(C1), IF(cond, a, b) and ROUND(x, 2). Arguments are separated by , or ;.
//!
//! Formulas work row by row over the columns they name. Column functions (MEAN, STDEV, N...)
//! reduce a column to one value that then applies to every row. Missing values carry through;
//! undefined results (1/0, SQRT(-1)) are missing.
//!
//! `calculate` adds what the super calculator needs: variables (x = 2.5, or x := 2.5, or
//! LET x = 2.5), read back by name, and `ans` for the last answer.
//!
//! Text is compared with `compare`, which v1 takes from the browser's `localeCompare`; the
//! browser build passes the same, and `code_points` is the order elsewhere. Positions are in
//! UTF-16 code units, as JavaScript counts them. Two differences from v1 cannot be helped: a bare
//! name is read with Unicode's Alphabetic property, a little wider than JavaScript's \p{L} (it
//! also takes combining vowel signs, where v1 stops the name), and a character outside the Basic
//! Multilingual Plane that cannot start a token is named whole in the error, where v1 names its
//! first UTF-16 half.

use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

use crate::format::{format_date, format_number};
use crate::js;
use crate::parse::parse_number;
use crate::regional::{DateOrder, Decimal, Regional};
use crate::worksheet::{CellValue, ColumnType, Value, Worksheet};
use statlab_core::distributions::DISTRIBUTION_FUNCTIONS;

/// Text order by Unicode code points, where no locale's order is at hand.
pub fn code_points(a: &str, b: &str) -> Ordering {
    a.cmp(b)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FormulaErrorCode {
    Empty,
    Unexpected,
    UnexpectedEnd,
    Unclosed,
    UnterminatedText,
    UnknownColumn,
    UnknownFunction,
    Arguments,
    NeedsNumbers,
    NeedsText,
    NeedsDates,
    CannotCompare,
    IfTypes,
    ReservedName,
    UnknownName,
    /// More than [`MAX_NESTING`] parentheses deep or [`MAX_TOKENS`] tokens long: past these the
    /// parser's and evaluator's recursion could run out of stack (M4 review).
    TooComplex,
}

/// The deepest nesting of parentheses a formula may have.
const MAX_NESTING: usize = 100;
/// The most tokens a formula may have, about 500 terms.
const MAX_TOKENS: usize = 1000;

/// Refuse a formula too deeply nested or too long to evaluate safely.
fn check_size(tokens: &[Token]) -> Outcome<()> {
    if tokens.len() > MAX_TOKENS {
        return fail(FormulaErrorCode::TooComplex, tokens[MAX_TOKENS].position, None);
    }
    let mut depth = 0usize;
    for token in tokens {
        if token.kind == TokenType::Op && token.value == "(" {
            depth += 1;
            if depth > MAX_NESTING {
                return fail(FormulaErrorCode::TooComplex, token.position, None);
            }
        } else if token.kind == TokenType::Op && token.value == ")" {
            depth = depth.saturating_sub(1);
        }
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormulaError {
    pub code: FormulaErrorCode,
    /// 0-based position in the formula, in UTF-16 code units.
    pub position: usize,
    /// The token, column or function the error is about.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub detail: Option<String>,
}

/// What a formula produced: one value per row, or a single value for a constant.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FormulaResult {
    #[serde(rename = "type")]
    pub kind: ColumnType,
    pub values: Vec<CellValue>,
}

/// A calculated value, kept in a variable: one value (scalar) or a column of them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FormulaValue {
    #[serde(rename = "type")]
    pub kind: ColumnType,
    pub values: Vec<CellValue>,
    pub scalar: bool,
}

/// Variables by name, in the order they were made; names ignore case.
pub type FormulaVariables = [(String, FormulaValue)];

type Outcome<T> = Result<T, FormulaError>;

fn fail<T>(code: FormulaErrorCode, position: usize, detail: Option<&str>) -> Outcome<T> {
    Err(FormulaError { code, position, detail: detail.map(str::to_owned) })
}

// ---- Tokens ------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TokenType {
    Number,
    Text,
    Label,
    Name,
    Word,
    Op,
    End,
}

#[derive(Clone, Debug)]
struct Token {
    kind: TokenType,
    value: String,
    position: usize,
}

const OPERATORS: [&str; 22] =
    ["**", "==", "<>", "!=", "<=", ">=", "&&", "||", "+", "-", "*", "/", "^", "&", "=", "<", ">", "(", ")", ",", ";", "!"];

/// `[\p{L}_]`, the first character of a bare name.
fn word_start(c: char) -> bool {
    c == '_' || (c.is_alphabetic() && !c.is_numeric())
}

/// `[\p{L}\p{N}_]`, the rest of it.
fn word_part(c: char) -> bool {
    c == '_' || c.is_alphabetic() || c.is_numeric()
}

/// The length in characters of v1's `NUMBER` at the start of `chars`:
/// `(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?`.
fn number_length(chars: &[char]) -> usize {
    let digits = |from: usize| chars[from..].iter().take_while(|c| c.is_ascii_digit()).count();
    let mut i = digits(0);
    if i > 0 {
        if chars.get(i) == Some(&'.') {
            i += 1;
            i += digits(i);
        }
    } else if chars.first() == Some(&'.') && digits(1) > 0 {
        i = 1 + digits(1);
    } else {
        return 0;
    }
    if matches!(chars.get(i), Some('e' | 'E')) {
        let sign = usize::from(matches!(chars.get(i + 1), Some('+' | '-')));
        let exponent = digits(i + 1 + sign);
        if exponent > 0 {
            i += 1 + sign + exponent;
        }
    }
    i
}

fn utf16_len(chars: &[char]) -> usize {
    chars.iter().map(|c| c.len_utf16()).sum()
}

fn tokenize(text: &str) -> Outcome<Vec<Token>> {
    let chars: Vec<char> = text.chars().collect();
    let mut tokens = vec![];
    let mut i = 0;
    let mut position = 0;
    let advance = |i: &mut usize, position: &mut usize, n: usize| {
        *position += utf16_len(&chars[*i..*i + n]);
        *i += n;
    };
    while i < chars.len() {
        let ch = chars[i];
        if js::is_space(ch) {
            advance(&mut i, &mut position, 1);
            continue;
        }
        let number = number_length(&chars[i..]);
        if number > 0 {
            tokens.push(Token { kind: TokenType::Number, value: chars[i..i + number].iter().collect(), position });
            advance(&mut i, &mut position, number);
            continue;
        }
        if ch == '"' || ch == '\'' {
            let start = position;
            let mut value = String::new();
            let mut j = i + 1;
            let mut closed = false;
            while j < chars.len() {
                if chars[j] == ch {
                    if chars.get(j + 1) != Some(&ch) {
                        closed = true;
                        break;
                    }
                    value.push(ch); // Doubled quote inside: one literal quote.
                    j += 2;
                } else {
                    value.push(chars[j]);
                    j += 1;
                }
            }
            if !closed {
                return fail(FormulaErrorCode::UnterminatedText, start, None);
            }
            tokens.push(Token { kind: if ch == '"' { TokenType::Text } else { TokenType::Name }, value, position: start });
            let consumed = j + 1 - i;
            advance(&mut i, &mut position, consumed);
            continue;
        }
        if word_start(ch) {
            let length = 1 + chars[i + 1..].iter().take_while(|c| word_part(**c)).count();
            let word: String = chars[i..i + length].iter().collect();
            let label = is_label(&word);
            tokens.push(Token { kind: if label { TokenType::Label } else { TokenType::Word }, value: word, position });
            advance(&mut i, &mut position, length);
            continue;
        }
        let rest: String = chars[i..chars.len().min(i + 2)].iter().collect();
        let Some(op) = OPERATORS.iter().find(|op| rest.starts_with(**op)) else {
            return fail(FormulaErrorCode::Unexpected, position, Some(&ch.to_string()));
        };
        tokens.push(Token { kind: TokenType::Op, value: (*op).to_owned(), position });
        advance(&mut i, &mut position, op.len());
    }
    tokens.push(Token { kind: TokenType::End, value: String::new(), position: js::length(text) });
    Ok(tokens)
}

/// `/^c\d+$/i`: a column label such as C1.
fn is_label(word: &str) -> bool {
    let mut chars = word.chars();
    matches!(chars.next(), Some('c' | 'C')) && word.len() > 1 && chars.all(|c| c.is_ascii_digit())
}

// ---- Syntax tree --------------------------------------------------------------------

#[derive(Clone, Debug)]
enum Node {
    Literal { value: Vector },
    Column { index: f64 },
    Unary { op: &'static str, arg: Box<Node>, position: usize },
    Binary { op: String, left: Box<Node>, right: Box<Node>, position: usize },
    Call { name: String, args: Vec<Node>, position: usize },
}

/// The column a name means, ignoring case.
fn column_index(worksheet: &Worksheet, name: &str) -> Option<usize> {
    let lower = name.to_lowercase();
    worksheet.columns.iter().position(|c| !c.name.is_empty() && c.name.to_lowercase() == lower)
}

struct Parser<'a> {
    tokens: Vec<Token>,
    i: usize,
    worksheet: &'a Worksheet,
    variables: Option<&'a FormulaVariables>,
}

impl Parser<'_> {
    fn peek(&self) -> &Token {
        &self.tokens[self.i]
    }

    fn is_op(&self, ops: &[&str]) -> bool {
        self.peek().kind == TokenType::Op && ops.contains(&self.peek().value.as_str())
    }

    fn is_word(&self, word: &str) -> bool {
        self.peek().kind == TokenType::Word && self.peek().value.to_uppercase() == word
    }

    fn column_by_name(&self, name: &str, position: usize) -> Outcome<Node> {
        match column_index(self.worksheet, name) {
            Some(index) => Ok(Node::Column { index: index as f64 }),
            None => fail(FormulaErrorCode::UnknownColumn, position, Some(name)),
        }
    }

    /// A bare word: a variable, else a column, else pi.
    fn named(&self, name: &str, position: usize) -> Outcome<Node> {
        if let Some(variable) = self.variables.and_then(|variables| find_variable(variables, name)) {
            return Ok(Node::Literal { value: variable_vector(variable) });
        }
        if column_index(self.worksheet, name).is_none() {
            if name.to_uppercase() == "PI" {
                return Ok(Node::Literal { value: scalar(Kind::Number, Scalar::Number(std::f64::consts::PI)) });
            }
            if self.variables.is_some() {
                return fail(FormulaErrorCode::UnknownName, position, Some(name));
            }
        }
        self.column_by_name(name, position)
    }

    fn binary_loop(&mut self, next: fn(&mut Self) -> Outcome<Node>, matches: fn(&Self) -> Option<String>) -> Outcome<Node> {
        let mut left = next(self)?;
        while let Some(op) = matches(self) {
            let position = self.peek().position;
            self.i += 1;
            let right = next(self)?;
            left = Node::Binary { op, left: Box::new(left), right: Box::new(right), position };
        }
        Ok(left)
    }

    fn or(&mut self) -> Outcome<Node> {
        self.binary_loop(Self::and, |p| (p.is_word("OR") || p.is_op(&["||"])).then(|| "or".to_owned()))
    }

    fn and(&mut self) -> Outcome<Node> {
        self.binary_loop(Self::not, |p| (p.is_word("AND") || p.is_op(&["&&"])).then(|| "and".to_owned()))
    }

    fn not(&mut self) -> Outcome<Node> {
        if self.is_word("NOT") || self.is_op(&["!"]) {
            let position = self.peek().position;
            self.i += 1;
            return Ok(Node::Unary { op: "not", arg: Box::new(self.not()?), position });
        }
        self.comparison()
    }

    fn comparison(&mut self) -> Outcome<Node> {
        let left = self.concat()?;
        if self.is_op(&["=", "==", "<>", "!=", "<", "<=", ">", ">="]) {
            let token = self.tokens[self.i].clone();
            self.i += 1;
            let op = match token.value.as_str() {
                "==" => "=".to_owned(),
                "!=" => "<>".to_owned(),
                other => other.to_owned(),
            };
            let right = self.concat()?;
            return Ok(Node::Binary { op, left: Box::new(left), right: Box::new(right), position: token.position });
        }
        Ok(left)
    }

    fn concat(&mut self) -> Outcome<Node> {
        self.binary_loop(Self::additive, |p| p.is_op(&["&"]).then(|| "&".to_owned()))
    }

    fn additive(&mut self) -> Outcome<Node> {
        self.binary_loop(Self::multiplicative, |p| p.is_op(&["+", "-"]).then(|| p.peek().value.clone()))
    }

    fn multiplicative(&mut self) -> Outcome<Node> {
        self.binary_loop(Self::unary, |p| p.is_op(&["*", "/"]).then(|| p.peek().value.clone()))
    }

    fn unary(&mut self) -> Outcome<Node> {
        if self.is_op(&["-", "+"]) {
            let token = self.tokens[self.i].clone();
            self.i += 1;
            let op = if token.value == "-" { "-" } else { "+" };
            return Ok(Node::Unary { op, arg: Box::new(self.unary()?), position: token.position });
        }
        self.power()
    }

    fn power(&mut self) -> Outcome<Node> {
        let base = self.primary()?;
        if self.is_op(&["^", "**"]) {
            let position = self.tokens[self.i].position;
            self.i += 1;
            let exponent = self.unary()?;
            return Ok(Node::Binary { op: "^".to_owned(), left: Box::new(base), right: Box::new(exponent), position });
        }
        Ok(base)
    }

    /// Fail at a missing ')' that `open` started.
    fn unclosed<T>(&self, open: usize) -> Outcome<T> {
        let token = self.peek();
        let end = token.kind == TokenType::End;
        let detail = (!token.value.is_empty()).then_some(token.value.as_str());
        fail(if end { FormulaErrorCode::Unclosed } else { FormulaErrorCode::Unexpected }, if end { open } else { token.position }, detail)
    }

    fn primary(&mut self) -> Outcome<Node> {
        let token = self.tokens[self.i].clone();
        match token.kind {
            TokenType::Number => {
                self.i += 1;
                Ok(Node::Literal { value: scalar(Kind::Number, Scalar::Number(js::number(&token.value))) })
            }
            TokenType::Text => {
                self.i += 1;
                Ok(Node::Literal { value: scalar(Kind::Text, Scalar::Text(token.value)) })
            }
            TokenType::Label => {
                self.i += 1;
                let index = js::number(&token.value[1..]) - 1.0;
                // A label past the worksheet's last column is a mistake, where v1 read it as
                // missing values (M4 review).
                if !(index >= 0.0 && index < self.worksheet.columns.len() as f64) {
                    return fail(FormulaErrorCode::UnknownColumn, token.position, Some(&token.value));
                }
                Ok(Node::Column { index })
            }
            TokenType::Name => {
                self.i += 1;
                self.column_by_name(&token.value, token.position)
            }
            TokenType::End => fail(FormulaErrorCode::UnexpectedEnd, token.position, None),
            TokenType::Word => {
                self.i += 1;
                if self.is_op(&["("]) {
                    let upper = token.value.to_uppercase();
                    let name = alias(&upper).unwrap_or(&upper).to_owned();
                    if arity(&name).is_none() {
                        return fail(FormulaErrorCode::UnknownFunction, token.position, Some(&token.value));
                    }
                    let open = self.peek().position;
                    self.i += 1;
                    let mut args = vec![];
                    if !self.is_op(&[")"]) {
                        args.push(self.or()?);
                        while self.is_op(&[",", ";"]) {
                            self.i += 1;
                            args.push(self.or()?);
                        }
                    }
                    if !self.is_op(&[")"]) {
                        return self.unclosed(open);
                    }
                    self.i += 1;
                    return Ok(Node::Call { name, args, position: token.position });
                }
                let upper = token.value.to_uppercase();
                if upper == "TRUE" || upper == "FALSE" {
                    return Ok(Node::Literal { value: scalar(Kind::Bool, Scalar::Bool(upper == "TRUE")) });
                }
                self.named(&token.value, token.position)
            }
            TokenType::Op if token.value == "*" => {
                self.i += 1;
                Ok(Node::Literal { value: scalar(Kind::Missing, Scalar::Null) })
            }
            TokenType::Op if token.value == "(" => {
                self.i += 1;
                let inner = self.or()?;
                if !self.is_op(&[")"]) {
                    return self.unclosed(token.position);
                }
                self.i += 1;
                Ok(inner)
            }
            TokenType::Op => fail(FormulaErrorCode::Unexpected, token.position, Some(&token.value)),
        }
    }
}

fn parse(tokens: Vec<Token>, worksheet: &Worksheet, variables: Option<&FormulaVariables>) -> Outcome<Node> {
    if tokens[0].kind == TokenType::End {
        return fail(FormulaErrorCode::Empty, 0, None);
    }
    let mut parser = Parser { tokens, i: 0, worksheet, variables };
    let tree = parser.or()?;
    if parser.peek().kind != TokenType::End {
        let token = parser.peek();
        return fail(FormulaErrorCode::Unexpected, token.position, Some(&token.value));
    }
    Ok(tree)
}

// ---- Values -------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Number,
    Text,
    Date,
    Bool,
    Missing,
}

#[derive(Clone, Debug, PartialEq)]
enum Scalar {
    Number(f64),
    Text(String),
    Bool(bool),
    Null,
}

/// A value per row, or one value for every row (scalar).
#[derive(Clone, Debug)]
struct Vector {
    kind: Kind,
    scalar: bool,
    values: Vec<Scalar>,
}

fn scalar(kind: Kind, value: Scalar) -> Vector {
    Vector { kind, scalar: true, values: vec![value] }
}

const NULL: Scalar = Scalar::Null;

fn at(v: &Vector, row: usize) -> &Scalar {
    if v.scalar { &v.values[0] } else { v.values.get(row).unwrap_or(&NULL) }
}

fn is_numeric(v: &Vector) -> bool {
    matches!(v.kind, Kind::Number | Kind::Bool | Kind::Missing)
}

fn as_number(value: &Scalar) -> Option<f64> {
    match value {
        Scalar::Number(x) => Some(*x),
        Scalar::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
        _ => None,
    }
}

fn finite(x: Option<f64>) -> Scalar {
    match x {
        Some(x) if x.is_finite() => Scalar::Number(x),
        _ => Scalar::Null,
    }
}

fn number(x: Option<f64>) -> Scalar {
    x.map_or(Scalar::Null, Scalar::Number)
}

struct Context<'a> {
    rows: usize,
    worksheet: &'a Worksheet,
    compare: &'a dyn Fn(&str, &str) -> Ordering,
}

/// Apply `f` row by row over the arguments; the result is scalar when every argument is.
fn rowwise(ctx: &Context, kind: Kind, args: &[&Vector], f: impl Fn(&[&Scalar]) -> Scalar) -> Vector {
    let is_scalar = args.iter().all(|a| a.scalar);
    let length = if is_scalar { 1 } else { ctx.rows };
    let mut row_values: Vec<&Scalar> = Vec::with_capacity(args.len());
    let values = (0..length)
        .map(|r| {
            row_values.clear();
            row_values.extend(args.iter().map(|a| at(a, r)));
            f(&row_values)
        })
        .collect();
    Vector { kind, scalar: is_scalar, values }
}

fn need_numbers(args: &[&Vector], position: usize, detail: &str) -> Outcome<()> {
    if args.iter().all(|a| is_numeric(a)) { Ok(()) } else { fail(FormulaErrorCode::NeedsNumbers, position, Some(detail)) }
}

fn need_text(args: &[&Vector], position: usize, name: &str) -> Outcome<()> {
    if args.iter().all(|a| matches!(a.kind, Kind::Text | Kind::Missing)) {
        Ok(())
    } else {
        fail(FormulaErrorCode::NeedsText, position, Some(name))
    }
}

/// All non-missing values of the arguments, for column functions.
fn collect<'a>(args: &'a [Vector], ctx: &Context) -> Vec<&'a Scalar> {
    let mut out = vec![];
    for a in args {
        let length = if a.scalar { 1 } else { ctx.rows };
        for r in 0..length {
            let v = at(a, r);
            if *v != Scalar::Null {
                out.push(v);
            }
        }
    }
    out
}

/// Neumaier's compensated sum, accurate for long columns of large, close values.
fn sum(values: &[f64]) -> f64 {
    let mut total = 0.0;
    let mut compensation = 0.0;
    for &x in values {
        let t = total + x;
        compensation += if f64::abs(total) >= f64::abs(x) { total - t + x } else { x - t + total };
        total = t;
    }
    total + compensation
}

fn mean(values: &[f64]) -> f64 {
    sum(values) / values.len() as f64
}

/// Sample variance by the corrected two-pass algorithm (Chan, Golub and LeVeque).
fn variance(values: &[f64]) -> Option<f64> {
    let n = values.len();
    if n < 2 {
        return None;
    }
    let m = mean(values);
    let deviations: Vec<f64> = values.iter().map(|x| x - m).collect();
    let d = sum(&deviations);
    let squares: Vec<f64> = deviations.iter().map(|x| x * x).collect();
    Some((sum(&squares) - (d * d) / n as f64) / (n - 1) as f64)
}

fn median(values: &[f64]) -> Option<f64> {
    // A NaN (such as MOD(1e400, 2)) has no place in the order, so the median is missing.
    if values.is_empty() || values.iter().any(|x| x.is_nan()) {
        return None;
    }
    let mut sorted = values.to_vec();
    // With no NaN, JavaScript's stable sort by a - b orders as total_cmp does, but for -0 and 0,
    // which a - b keeps in place and total_cmp would not; a stable sort by partial_cmp keeps them.
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
    let mid = sorted.len() >> 1;
    Some(if sorted.len() % 2 == 1 { sorted[mid] } else { (sorted[mid - 1] + sorted[mid]) / 2.0 })
}

/// Round half away from zero to `digits` decimals, decimally: ROUND(1.005, 2) is 1.01.
fn round_to(x: f64, digits: f64) -> f64 {
    let shift = |value: f64, by: f64| {
        if !value.is_finite() {
            return f64::NAN;
        }
        let text = js::to_exponential(value);
        let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, ""));
        js::number(&format!("{mantissa}e{}", js::number_to_string(js::number(exponent) + by)))
    };
    let shifted = shift(x.abs(), digits);
    // A number too large to shift has no decimals to round (ROUND(1e300, 10) is 1e300).
    if x.is_finite() && (!shifted.is_finite() || shifted >= 9_007_199_254_740_992.0) {
        return x;
    }
    js::sign(x) * shift(js::round(shifted), -digits)
}

const YMD: Regional = Regional { decimal: Decimal::Point, date_order: DateOrder::Ymd };

fn to_text(v: &Scalar, kind: Kind) -> Option<String> {
    match v {
        Scalar::Null => None,
        Scalar::Text(s) => Some(s.clone()),
        Scalar::Bool(b) => Some(if *b { "TRUE" } else { "FALSE" }.to_owned()),
        Scalar::Number(x) => Some(if kind == Kind::Date { format_date(*x, YMD) } else { format_number(*x, YMD) }),
    }
}

/// A date's part, read as JavaScript's UTC getters do: NaN past the dates a Date holds.
fn date_part(x: f64, part: fn(&js::UtcDate) -> f64) -> f64 {
    js::UtcDate::new(x).as_ref().map_or(f64::NAN, part)
}

/// `[min, max]` arguments of each function, in v1's order (the calculator lists them so).
fn arity(name: &str) -> Option<(usize, usize)> {
    const MANY: usize = usize::MAX;
    Some(match name {
        "ABS" | "SQRT" | "EXP" | "LN" | "LOG10" | "SIN" | "COS" | "TAN" | "ASIN" | "ACOS" | "ATAN" | "SIGN" | "FLOOR" | "CEILING" => (1, 1),
        "ROUND" => (1, 2),
        "MOD" => (2, 2),
        "PI" => (0, 0),
        "ISMISSING" => (1, 1),
        "IF" => (3, 3),
        "MEAN" | "MEDIAN" | "STDEV" | "SUM" | "MIN" | "MAX" | "RANGE" | "N" | "COUNT" | "NMISS" => (1, MANY),
        "UPPER" | "LOWER" | "TRIM" | "LEN" => (1, 1),
        "LEFT" | "RIGHT" => (1, 2),
        "MID" => (1, 3),
        "CONCATENATE" => (1, MANY),
        "TEXT" | "VALUE" => (1, 1),
        "YEAR" | "MONTH" | "DAY" | "HOUR" | "MINUTE" | "SECOND" | "WEEKDAY" => (1, 1),
        "DATE" => (3, 3),
        _ => {
            let (_, spec) = DISTRIBUTION_FUNCTIONS.iter().find(|(known, _)| *known == name)?;
            (spec.required, spec.required + spec.defaults.len())
        }
    })
}

const ROW_FUNCTIONS: [&str; 47] = [
    "ABS",
    "SQRT",
    "EXP",
    "LN",
    "LOG10",
    "SIN",
    "COS",
    "TAN",
    "ASIN",
    "ACOS",
    "ATAN",
    "SIGN",
    "FLOOR",
    "CEILING",
    "ROUND",
    "MOD",
    "PI",
    "ISMISSING",
    "IF",
    "MEAN",
    "MEDIAN",
    "STDEV",
    "SUM",
    "MIN",
    "MAX",
    "RANGE",
    "N",
    "COUNT",
    "NMISS",
    "UPPER",
    "LOWER",
    "TRIM",
    "LEN",
    "LEFT",
    "RIGHT",
    "MID",
    "CONCATENATE",
    "TEXT",
    "VALUE",
    "YEAR",
    "MONTH",
    "DAY",
    "HOUR",
    "MINUTE",
    "SECOND",
    "WEEKDAY",
    "DATE",
];

/// Function names the calculator offers, for its list, in v1's order: these, then the probability
/// functions, factorials and combinations.
pub fn formula_functions() -> Vec<&'static str> {
    ROW_FUNCTIONS.iter().copied().chain(DISTRIBUTION_FUNCTIONS.iter().map(|(name, _)| *name)).collect()
}

fn alias(name: &str) -> Option<&'static str> {
    Some(match name {
        "LOG" | "LOGTEN" => "LOG10",
        "CEIL" => "CEILING",
        "AVERAGE" => "MEAN",
        "STD" => "STDEV",
        "LENGTH" => "LEN",
        "SUBSTRING" => "MID",
        "NORMSDIST" => "NORMCDF",
        "NORMSINV" => "NORMINV",
        _ => return None,
    })
}

/// A numeric function of one value; missing in, missing out.
fn math1(ctx: &Context, x: &Vector, position: usize, name: &str, f: fn(f64) -> f64) -> Outcome<Vector> {
    need_numbers(&[x], position, name)?;
    Ok(rowwise(ctx, Kind::Number, &[x], |v| as_number(v[0]).map_or(Scalar::Null, |n| finite(Some(f(n))))))
}

/// A column function over numbers (or dates for MIN, MAX and RANGE).
fn aggregate(
    ctx: &Context,
    args: &[Vector],
    position: usize,
    name: &str,
    allow_dates: bool,
    date_result: bool,
    f: fn(&[f64]) -> Option<f64>,
) -> Outcome<Vector> {
    let dates = args.iter().any(|a| a.kind == Kind::Date);
    if !args.iter().all(|a| is_numeric(a) || (allow_dates && a.kind == Kind::Date)) {
        return fail(FormulaErrorCode::NeedsNumbers, position, Some(name));
    }
    let numbers: Vec<f64> = collect(args, ctx).into_iter().filter_map(as_number).collect();
    let result = if numbers.is_empty() { Scalar::Null } else { finite(f(&numbers)) };
    Ok(scalar(if dates && date_result { Kind::Date } else { Kind::Number }, result))
}

fn smallest(values: &[f64]) -> Option<f64> {
    Some(values.iter().fold(f64::INFINITY, |m, &x| js::min(m, x)))
}

fn largest(values: &[f64]) -> Option<f64> {
    Some(values.iter().fold(f64::NEG_INFINITY, |m, &x| js::max(m, x)))
}

/// A text function of one text and `extra` numbers; an empty text result is missing.
fn text1(ctx: &Context, args: &[Vector], position: usize, name: &str, kind: Kind, f: impl Fn(&str, &[f64]) -> Scalar) -> Outcome<Vector> {
    need_text(&[&args[0]], position, name)?;
    let rest: Vec<&Vector> = args[1..].iter().collect();
    need_numbers(&rest, position, name)?;
    let all: Vec<&Vector> = args.iter().collect();
    Ok(rowwise(ctx, kind, &all, |values| {
        let numbers: Option<Vec<f64>> = values[1..].iter().map(|v| as_number(v)).collect();
        let (Scalar::Text(s), Some(numbers)) = (values[0], numbers) else {
            return Scalar::Null;
        };
        match f(s, &numbers) {
            Scalar::Text(out) if out.is_empty() => Scalar::Null,
            out => out,
        }
    }))
}

fn run_function(ctx: &Context, name: &str, args: &[Vector], position: usize) -> Outcome<Vector> {
    let arg = |i: usize| &args[i];
    let refs: Vec<&Vector> = args.iter().collect();
    match name {
        "ABS" => math1(ctx, arg(0), position, name, f64::abs),
        "SQRT" => math1(ctx, arg(0), position, name, |x| if x < 0.0 { f64::NAN } else { x.sqrt() }),
        "EXP" => math1(ctx, arg(0), position, name, js::exp),
        "LN" => math1(ctx, arg(0), position, name, |x| if x <= 0.0 { f64::NAN } else { libm::log(x) }),
        "LOG10" => math1(ctx, arg(0), position, name, |x| if x <= 0.0 { f64::NAN } else { libm::log10(x) }),
        "SIN" => math1(ctx, arg(0), position, name, libm::sin),
        "COS" => math1(ctx, arg(0), position, name, libm::cos),
        "TAN" => math1(ctx, arg(0), position, name, libm::tan),
        "ASIN" => math1(ctx, arg(0), position, name, libm::asin),
        "ACOS" => math1(ctx, arg(0), position, name, libm::acos),
        "ATAN" => math1(ctx, arg(0), position, name, libm::atan),
        "SIGN" => math1(ctx, arg(0), position, name, js::sign),
        "FLOOR" => math1(ctx, arg(0), position, name, f64::floor),
        "CEILING" => math1(ctx, arg(0), position, name, f64::ceil),
        "ROUND" => {
            need_numbers(&refs, position, name)?;
            Ok(rowwise(ctx, Kind::Number, &refs, |v| {
                let digits = if v.len() > 1 { as_number(v[1]) } else { Some(0.0) };
                match (as_number(v[0]), digits) {
                    (Some(n), Some(digits)) => finite(Some(round_to(n, digits.trunc()))),
                    _ => Scalar::Null,
                }
            }))
        }
        "MOD" => {
            need_numbers(&refs, position, name)?;
            Ok(rowwise(ctx, Kind::Number, &refs, |v| match (as_number(v[0]), as_number(v[1])) {
                // fmod is exact; x − y·floor(x/y) gave MOD(1e20, 3) = 0 where it is 1. The
                // remainder takes the divisor's sign, as before.
                (Some(x), Some(y)) if y != 0.0 => {
                    let r = libm::fmod(x, y);
                    Scalar::Number(if r != 0.0 && (r < 0.0) != (y < 0.0) { r + y } else { r })
                }
                _ => Scalar::Null,
            }))
        }
        "PI" => Ok(scalar(Kind::Number, Scalar::Number(std::f64::consts::PI))),
        "ISMISSING" => Ok(rowwise(ctx, Kind::Bool, &refs, |v| Scalar::Bool(*v[0] == Scalar::Null))),
        "IF" => {
            if !is_numeric(arg(0)) {
                return fail(FormulaErrorCode::NeedsNumbers, position, Some(name));
            }
            let kinds: Vec<Kind> = [arg(1).kind, arg(2).kind]
                .into_iter()
                .filter(|k| *k != Kind::Missing)
                .map(|k| if k == Kind::Bool { Kind::Number } else { k })
                .collect();
            if kinds.len() == 2 && kinds[0] != kinds[1] {
                return fail(FormulaErrorCode::IfTypes, position, Some(name));
            }
            let kind = kinds.first().copied().unwrap_or(Kind::Number);
            Ok(rowwise(ctx, kind, &refs, |v| match as_number(v[0]) {
                None => Scalar::Null,
                Some(n) => (if n != 0.0 { v[1] } else { v[2] }).clone(),
            }))
        }

        // Column functions
        "MEAN" => aggregate(ctx, args, position, name, false, false, |v| Some(mean(v))),
        "MEDIAN" => aggregate(ctx, args, position, name, false, false, median),
        "STDEV" => aggregate(ctx, args, position, name, false, false, |v| variance(v).map(|v| js::max(v, 0.0).sqrt())),
        "SUM" => aggregate(ctx, args, position, name, false, false, |v| Some(sum(v))),
        "MIN" => aggregate(ctx, args, position, name, true, true, smallest),
        "MAX" => aggregate(ctx, args, position, name, true, true, largest),
        "RANGE" => {
            let result = aggregate(ctx, args, position, name, true, false, |v| Some(largest(v)? - smallest(v)?))?;
            // A range of dates is a number of days.
            let days = args.iter().any(|a| a.kind == Kind::Date);
            let value = match result.values[0] {
                Scalar::Number(x) if days => Scalar::Number(x / js::DAY_MS),
                ref other => other.clone(),
            };
            Ok(scalar(Kind::Number, value))
        }
        "N" => Ok(scalar(Kind::Number, Scalar::Number(collect(args, ctx).len() as f64))),
        // A column counts its own rows, not the longest column the formula mentions (M4 review).
        "COUNT" => {
            Ok(scalar(Kind::Number, Scalar::Number(args.iter().map(|a| if a.scalar { 1 } else { a.values.len() }).sum::<usize>() as f64)))
        }
        "NMISS" => {
            let total: usize = args.iter().map(|a| if a.scalar { 1 } else { a.values.len() }).sum();
            Ok(scalar(Kind::Number, Scalar::Number((total - collect(args, ctx).len()) as f64)))
        }

        // Text
        "UPPER" => text1(ctx, args, position, name, Kind::Text, |s, _| Scalar::Text(s.to_uppercase())),
        "LOWER" => text1(ctx, args, position, name, Kind::Text, |s, _| Scalar::Text(s.to_lowercase())),
        "TRIM" => text1(ctx, args, position, name, Kind::Text, |s, _| Scalar::Text(js::trim(s).to_owned())),
        "LEN" => text1(ctx, args, position, name, Kind::Number, |s, _| Scalar::Number(js::length(s) as f64)),
        "LEFT" => text1(ctx, args, position, name, Kind::Text, |s, n| {
            Scalar::Text(js::slice(s, 0.0, Some(js::max(0.0, n.first().copied().unwrap_or(f64::NAN)))))
        }),
        "RIGHT" => text1(ctx, args, position, name, Kind::Text, |s, n| {
            let n = n.first().copied().unwrap_or(f64::NAN);
            Scalar::Text(if n <= 0.0 { String::new() } else { js::slice(s, -n, None) })
        }),
        "MID" => text1(ctx, args, position, name, Kind::Text, |s, n| {
            let (start, length) = (n.first().copied().unwrap_or(f64::NAN), n.get(1).copied().unwrap_or(f64::NAN));
            let from = js::max(0.0, start - 1.0);
            Scalar::Text(js::slice(s, from, Some(from + js::max(0.0, length))))
        }),
        "CONCATENATE" => Ok(rowwise(ctx, Kind::Text, &refs, |values| {
            let parts: Option<Vec<String>> = values.iter().zip(args).map(|(v, a)| to_text(v, a.kind)).collect();
            parts.map_or(Scalar::Null, |parts| Scalar::Text(parts.concat()))
        })),
        "TEXT" => Ok(rowwise(ctx, Kind::Text, &refs, |v| to_text(v[0], arg(0).kind).map_or(Scalar::Null, Scalar::Text))),
        "VALUE" => {
            need_text(&refs, position, name)?;
            Ok(rowwise(ctx, Kind::Number, &refs, |v| match v[0] {
                Scalar::Text(s) => number(parse_number(s, Decimal::Point)),
                _ => Scalar::Null,
            }))
        }

        // Dates
        "YEAR" | "MONTH" | "DAY" | "HOUR" | "MINUTE" | "SECOND" | "WEEKDAY" => {
            if !matches!(arg(0).kind, Kind::Date | Kind::Missing) {
                return fail(FormulaErrorCode::NeedsDates, position, Some(name));
            }
            let part: fn(&js::UtcDate) -> f64 = match name {
                "YEAR" => |d| d.year,
                "MONTH" => |d| d.month + 1.0,
                "DAY" => |d| d.day,
                "HOUR" => |d| d.hours,
                "MINUTE" => |d| d.minutes,
                "SECOND" => |d| d.seconds,
                _ => |d| (d.weekday + 6.0) % 7.0 + 1.0,
            };
            Ok(rowwise(ctx, Kind::Number, &refs, |v| match v[0] {
                Scalar::Number(x) => Scalar::Number(date_part(*x, part)),
                _ => Scalar::Null,
            }))
        }
        "DATE" => {
            need_numbers(&refs, position, name)?;
            Ok(rowwise(ctx, Kind::Date, &refs, |v| {
                let (Some(year), Some(month), Some(day)) = (as_number(v[0]), as_number(v[1]), as_number(v[2])) else {
                    return Scalar::Null;
                };
                // new Date(0).setUTCFullYear(year, month - 1, day), kept only if the month and day
                // came out as given.
                let time = js::make_day(year, month - 1.0, day).and_then(|d| js::time_clip(d * js::DAY_MS));
                let valid = time.and_then(js::UtcDate::new).is_some_and(|d| d.month == month - 1.0 && d.day == day);
                if valid { number(time) } else { Scalar::Null }
            }))
        }

        // Probability distributions, factorials and combinations
        _ => {
            let (_, spec) = DISTRIBUTION_FUNCTIONS.iter().find(|(known, _)| *known == name).expect("a known function");
            need_numbers(&refs, position, name)?;
            Ok(rowwise(ctx, Kind::Number, &refs, |values| {
                let numbers: Option<Vec<f64>> = values.iter().map(|v| as_number(v)).collect();
                let Some(mut full) = numbers else {
                    return Scalar::Null;
                };
                let given = full.len();
                full.extend_from_slice(&spec.defaults[given - spec.required..]);
                finite((spec.function)(&full))
            }))
        }
    }
}

// ---- Evaluation ---------------------------------------------------------------------

fn column_vector(worksheet: &Worksheet, index: f64) -> Vector {
    let column = if index >= 0.0 && index.fract() == 0.0 { worksheet.columns.get(index as usize) } else { None };
    let Some(column) = column else {
        return Vector { kind: Kind::Missing, scalar: false, values: vec![] };
    };
    let kind = match column.kind {
        ColumnType::Numeric => Kind::Number,
        ColumnType::Text => Kind::Text,
        ColumnType::Date => Kind::Date,
    };
    let values = column
        .values
        .iter()
        .map(|value| match value {
            None => Scalar::Null,
            Some(Value::Number(x)) => Scalar::Number(*x),
            Some(Value::Text(s)) => Scalar::Text(s.clone()),
        })
        .collect();
    Vector { kind, scalar: false, values }
}

fn evaluate(node: &Node, ctx: &Context) -> Outcome<Vector> {
    match node {
        Node::Literal { value } => Ok(value.clone()),
        Node::Column { index } => Ok(column_vector(ctx.worksheet, *index)),
        Node::Unary { op, arg, position } => {
            let arg = evaluate(arg, ctx)?;
            if *op == "not" {
                need_numbers(&[&arg], *position, "NOT")?;
                return Ok(rowwise(ctx, Kind::Bool, &[&arg], |v| as_number(v[0]).map_or(Scalar::Null, |n| Scalar::Bool(n == 0.0))));
            }
            need_numbers(&[&arg], *position, op)?;
            let negate = *op == "-";
            Ok(rowwise(ctx, Kind::Number, &[&arg], |v| {
                as_number(v[0]).map_or(Scalar::Null, |n| Scalar::Number(if negate { -n } else { n }))
            }))
        }
        Node::Call { name, args, position } => {
            let (min, max) = arity(name).expect("parsed functions are known");
            if args.len() < min || args.len() > max {
                return fail(FormulaErrorCode::Arguments, *position, Some(name));
            }
            let values = args.iter().map(|arg| evaluate(arg, ctx)).collect::<Outcome<Vec<_>>>()?;
            run_function(ctx, name, &values, *position)
        }
        Node::Binary { op, left, right, position } => {
            let a = evaluate(left, ctx)?;
            let b = evaluate(right, ctx)?;
            binary(op, &a, &b, *position, ctx)
        }
    }
}

fn compare_kind(v: &Vector) -> Option<Kind> {
    match v.kind {
        Kind::Missing => None,
        Kind::Bool => Some(Kind::Number),
        other => Some(other),
    }
}

fn binary(op: &str, a: &Vector, b: &Vector, position: usize, ctx: &Context) -> Outcome<Vector> {
    if op == "&" {
        return Ok(rowwise(ctx, Kind::Text, &[a, b], |v| match (to_text(v[0], a.kind), to_text(v[1], b.kind)) {
            (Some(s), Some(t)) => Scalar::Text(s + &t),
            _ => Scalar::Null,
        }));
    }
    if op == "and" || op == "or" {
        need_numbers(&[a, b], position, &op.to_uppercase())?;
        let and = op == "and";
        return Ok(rowwise(ctx, Kind::Bool, &[a, b], |v| match (as_number(v[0]), as_number(v[1])) {
            (Some(p), Some(q)) => Scalar::Bool(if and { p != 0.0 && q != 0.0 } else { p != 0.0 || q != 0.0 }),
            _ => Scalar::Null,
        }));
    }
    if let Some(test) = comparison(op) {
        if let (Some(x), Some(y)) = (compare_kind(a), compare_kind(b))
            && x != y
        {
            return fail(FormulaErrorCode::CannotCompare, position, Some(op));
        }
        return Ok(rowwise(ctx, Kind::Bool, &[a, b], |v| match (v[0], v[1]) {
            (Scalar::Null, _) | (_, Scalar::Null) => Scalar::Null,
            (Scalar::Text(x), Scalar::Text(y)) => {
                let c = if x == y { 0.0 } else { ordering_sign((ctx.compare)(x, y)) };
                Scalar::Bool(test(c))
            }
            (x, y) => match (as_number(x), as_number(y)) {
                (Some(p), Some(q)) => Scalar::Bool(test(p - q)),
                _ => Scalar::Null,
            },
        }));
    }

    // Arithmetic, with dates: date ± days, date - date in days.
    let is_date = |v: &Vector| v.kind == Kind::Date;
    let numeric_or = |v: &Vector, allow_date: bool| is_numeric(v) || (allow_date && is_date(v));
    let mut kind = Kind::Number;
    let mut days_between = false;
    if op == "+" && (is_date(a) || is_date(b)) {
        if is_date(a) && is_date(b) {
            return fail(FormulaErrorCode::NeedsNumbers, position, Some(op));
        }
        kind = Kind::Date;
    } else if op == "-" && is_date(a) {
        kind = if is_date(b) { Kind::Number } else { Kind::Date };
        days_between = is_date(b);
    }
    if !numeric_or(a, op == "+" || op == "-") || !numeric_or(b, op == "+" || (op == "-" && is_date(a))) {
        return fail(FormulaErrorCode::NeedsNumbers, position, Some(op));
    }
    // Day counts added to or taken from a date are in days.
    let (a_days, b_days) = (kind == Kind::Date && !is_date(a), kind == Kind::Date && !is_date(b));
    Ok(rowwise(ctx, kind, &[a, b], |v| {
        let (Some(p), Some(q)) = (as_number(v[0]), as_number(v[1])) else {
            return Scalar::Null;
        };
        let l = if a_days { p * js::DAY_MS } else { p };
        let r = if b_days { q * js::DAY_MS } else { q };
        match op {
            "+" => finite(Some(l + r)),
            "-" => finite(Some(if days_between { (l - r) / js::DAY_MS } else { l - r })),
            "*" => finite(Some(l * r)),
            "/" => {
                if r == 0.0 {
                    Scalar::Null
                } else {
                    finite(Some(l / r))
                }
            }
            _ => finite(Some(js::pow(l, r))),
        }
    }))
}

fn ordering_sign(ordering: Ordering) -> f64 {
    match ordering {
        Ordering::Less => -1.0,
        Ordering::Equal => 0.0,
        Ordering::Greater => 1.0,
    }
}

fn comparison(op: &str) -> Option<fn(f64) -> bool> {
    Some(match op {
        "=" => |c| c == 0.0,
        "<>" => |c| c != 0.0,
        "<" => |c| c < 0.0,
        "<=" => |c| c <= 0.0,
        ">" => |c| c > 0.0,
        ">=" => |c| c >= 0.0,
        _ => return None,
    })
}

/// The lengths of the columns (and column variables) a formula reads, to know how many rows it
/// covers.
fn referenced_lengths(node: &Node, worksheet: &Worksheet, out: &mut Vec<usize>) {
    match node {
        Node::Column { index } => out.push(column_vector_length(worksheet, *index)),
        Node::Literal { value } if !value.scalar => out.push(value.values.len()),
        Node::Literal { .. } => {}
        Node::Unary { arg, .. } => referenced_lengths(arg, worksheet, out),
        Node::Binary { left, right, .. } => {
            referenced_lengths(left, worksheet, out);
            referenced_lengths(right, worksheet, out);
        }
        Node::Call { args, .. } => args.iter().for_each(|arg| referenced_lengths(arg, worksheet, out)),
    }
}

fn column_vector_length(worksheet: &Worksheet, index: f64) -> usize {
    if index >= 0.0 && index.fract() == 0.0 { worksheet.columns.get(index as usize).map_or(0, |c| c.values.len()) } else { 0 }
}

/// Parse and evaluate.
fn run(
    text: &str,
    worksheet: &Worksheet,
    variables: Option<&FormulaVariables>,
    compare: &dyn Fn(&str, &str) -> Ordering,
) -> Outcome<FormulaValue> {
    let tokens = tokenize(text)?;
    check_size(&tokens)?;
    let tree = parse(tokens, worksheet, variables)?;
    let mut lengths = vec![];
    referenced_lengths(&tree, worksheet, &mut lengths);
    let rows = lengths.into_iter().fold(1, usize::max);
    let ctx = Context { rows, worksheet, compare };
    let vector = evaluate(&tree, &ctx)?;
    let take = if vector.scalar { 1 } else { rows.min(vector.values.len()) };
    let kind = match vector.kind {
        Kind::Text => ColumnType::Text,
        Kind::Date => ColumnType::Date,
        _ => ColumnType::Numeric,
    };
    let values = vector.values[..take]
        .iter()
        .map(|v| match v {
            Scalar::Null => None,
            Scalar::Bool(b) => Some(Value::Number(if *b { 1.0 } else { 0.0 })),
            Scalar::Text(s) => (!s.is_empty()).then(|| Value::Text(s.clone())),
            Scalar::Number(x) => x.is_finite().then_some(Value::Number(*x)),
        })
        .collect();
    Ok(FormulaValue { kind, values, scalar: vector.scalar })
}

/// Evaluate a formula against the worksheet.
pub fn evaluate_formula(
    text: &str,
    worksheet: &Worksheet,
    compare: &dyn Fn(&str, &str) -> Ordering,
) -> Result<FormulaResult, FormulaError> {
    let FormulaValue { kind, values, .. } = run(text, worksheet, None, compare)?;
    Ok(FormulaResult { kind, values })
}

// ---- Variables, for the super calculator ---------------------------------------------

fn find_variable<'a>(variables: &'a FormulaVariables, name: &str) -> Option<&'a FormulaValue> {
    let lower = name.to_lowercase();
    variables.iter().find(|(key, _)| key.to_lowercase() == lower).map(|(_, value)| value)
}

fn variable_vector(value: &FormulaValue) -> Vector {
    let kind = match value.kind {
        ColumnType::Numeric => Kind::Number,
        ColumnType::Text => Kind::Text,
        ColumnType::Date => Kind::Date,
    };
    let to_scalar = |v: &CellValue| match v {
        None => Scalar::Null,
        Some(Value::Number(x)) => Scalar::Number(*x),
        Some(Value::Text(s)) => Scalar::Text(s.clone()),
    };
    let values = if value.scalar {
        vec![value.values.first().map_or(Scalar::Null, to_scalar)]
    } else {
        value.values.iter().map(to_scalar).collect()
    };
    Vector { kind, scalar: value.scalar, values }
}

/// `/^(c\d+|true|false)$/i`: lines that start like this compare instead (C1 = 5 is a test on the
/// column).
fn compares(name: &str) -> bool {
    is_label(name) || name.eq_ignore_ascii_case("true") || name.eq_ignore_ascii_case("false")
}

/// Whether a name is taken by a function, a keyword or `ans`, so a variable cannot use it.
pub fn is_reserved_name(name: &str) -> bool {
    let upper = name.to_uppercase();
    matches!(upper.as_str(), "AND" | "OR" | "NOT" | "ANS") || arity(&upper).is_some() || alias(&upper).is_some() || compares(name)
}

/// v1's `ASSIGNMENT`, `^(\s*(?:let\s+)?)([\p{L}_][\p{L}\p{N}_]*)\s*(?::=|=(?!=))\s*` (ignoring
/// case): the leading part's length, the name and the whole match's length, in UTF-16 units.
fn assignment(input: &str) -> Option<(usize, String, usize)> {
    let spaces = |s: &str| s.len() - s.trim_start_matches(js::is_space).len();
    let lead = spaces(input);
    let after_let = {
        let rest = &input[lead..];
        let word = rest.get(..3).filter(|w| w.eq_ignore_ascii_case("let"));
        word.and_then(|_| {
            let gap = spaces(&rest[3..]);
            (gap > 0).then_some(lead + 3 + gap)
        })
    };
    // With `let ` first, then without, as the regular expression backtracks.
    for start in after_let.into_iter().chain([lead]) {
        let rest = &input[start..];
        let mut chars = rest.char_indices();
        let Some((_, first)) = chars.next() else { continue };
        if !word_start(first) {
            continue;
        }
        let end = chars.find(|(_, c)| !word_part(*c)).map_or(rest.len(), |(i, _)| i);
        let name = &rest[..end];
        let after = &rest[end..];
        let gap = spaces(after);
        let tail = &after[gap..];
        let op = if tail.starts_with(":=") {
            2
        } else if tail.starts_with('=') && !tail[1..].starts_with('=') {
            1
        } else {
            continue;
        };
        let matched = start + end + gap + op;
        let matched = matched + spaces(&input[matched..]);
        return Some((js::length(&input[..start]), name.to_owned(), js::length(&input[..matched])));
    }
    None
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Calculation {
    /// The variable the result was stored in, if the line named one.
    pub name: Option<String>,
    pub value: FormulaValue,
}

/// Evaluate one line of the super calculator: a formula, or `name = formula` to store the result
/// in a variable. Variables shadow bare column names; quoted names and labels such as C1 always
/// mean columns. The worksheet never changes.
pub fn calculate(
    input: &str,
    worksheet: &Worksheet,
    variables: &FormulaVariables,
    compare: &dyn Fn(&str, &str) -> Ordering,
) -> Result<Calculation, FormulaError> {
    let matched = assignment(input).filter(|(_, name, _)| !compares(name));
    let offset = matched.as_ref().map_or(0, |(_, _, length)| *length);
    if let Some((lead, name, _)) = &matched
        && is_reserved_name(name)
    {
        return fail(FormulaErrorCode::ReservedName, *lead, Some(name));
    }
    let rest = js::slice(input, offset as f64, None);
    match run(&rest, worksheet, Some(variables), compare) {
        Ok(value) => Ok(Calculation { name: matched.map(|(_, name, _)| name), value }),
        Err(error) => Err(FormulaError { position: error.position + offset, ..error }),
    }
}

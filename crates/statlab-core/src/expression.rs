//! A curve's formula, as nonlinear regression takes it (P11): read from text, evaluated with its
//! exact first and second derivatives by its parameters, and written back as text, as Python and
//! as its own derivatives.
//!
//! The grammar is the arithmetic of StatLab's formula language (statlab-data's `formula.rs`), so
//! that what works in Calc reads the same here: numbers with a decimal point, names, names in
//! 'quotes', + − * / ^ (or **), parentheses and functions, with −2^2 = −4 and 2^3^2 = 2^9. There
//! is nothing else to it: no columns, no text, no comparisons, and nothing that runs.
//!
//! A formula is read first and bound to its predictors after: a name that is one of the
//! predictors' (ignoring case) stands for it, `pi` for π, and every other name is a parameter.
//!
//! The derivatives come from forward automatic differentiation on the formula's operations in
//! reverse Polish order, in doubles or in double-double ([`Real`]), so they are exact up to
//! rounding; [`Expression::derivative`] writes the same first derivatives as formulas, for the
//! Python that Show code gives.

use crate::elementary::Real;

/// The most operations and the deepest nesting a formula may have.
const MOST_TOKENS: usize = 1000;
const MOST_NESTING: usize = 100;
/// The most parameters a curve may have.
pub const MOST_PARAMETERS: usize = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExpressionErrorCode {
    Empty,
    /// A character or word that does not belong where it is.
    Unexpected,
    UnexpectedEnd,
    /// An open parenthesis never closed.
    Unclosed,
    /// An open quote never closed.
    Unterminated,
    UnknownFunction,
    /// A function given the wrong number of arguments.
    Arguments,
    TooComplex,
}

/// Why a formula could not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpressionError {
    pub code: ExpressionErrorCode,
    /// The word, character or function it is about.
    pub detail: String,
    /// Where, in characters from 1.
    pub place: usize,
}

type Outcome<T> = Result<T, ExpressionError>;

fn fail<T>(code: ExpressionErrorCode, place: usize, detail: &str) -> Outcome<T> {
    Err(ExpressionError { code, detail: detail.to_owned(), place })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Function {
    Exp,
    Ln,
    Log10,
    Sqrt,
    Abs,
    Sin,
    Cos,
    Tan,
    Asin,
    Acos,
    Atan,
    Sinh,
    Cosh,
    Tanh,
}

const FUNCTIONS: [(&str, Function); 17] = [
    ("EXP", Function::Exp),
    ("LN", Function::Ln),
    ("LOG10", Function::Log10),
    ("LOG", Function::Log10),
    ("LOGTEN", Function::Log10),
    ("SQRT", Function::Sqrt),
    ("ABS", Function::Abs),
    ("SIN", Function::Sin),
    ("COS", Function::Cos),
    ("TAN", Function::Tan),
    ("ASIN", Function::Asin),
    ("ACOS", Function::Acos),
    ("ATAN", Function::Atan),
    ("ARCTAN", Function::Atan),
    ("SINH", Function::Sinh),
    ("COSH", Function::Cosh),
    ("TANH", Function::Tanh),
];

impl Function {
    /// Its name as StatLab writes it.
    pub fn name(self) -> &'static str {
        match self {
            Function::Exp => "exp",
            Function::Ln => "ln",
            Function::Log10 => "log10",
            Function::Sqrt => "sqrt",
            Function::Abs => "abs",
            Function::Sin => "sin",
            Function::Cos => "cos",
            Function::Tan => "tan",
            Function::Asin => "asin",
            Function::Acos => "acos",
            Function::Atan => "atan",
            Function::Sinh => "sinh",
            Function::Cosh => "cosh",
            Function::Tanh => "tanh",
        }
    }

    /// NumPy's name for it.
    fn numpy(self) -> &'static str {
        match self {
            Function::Ln => "log",
            Function::Asin => "arcsin",
            Function::Acos => "arccos",
            Function::Atan => "arctan",
            other => other.name(),
        }
    }
}

/// A formula's syntax tree, its names as `N` holds them.
#[derive(Clone, Debug, PartialEq)]
pub enum Node<N> {
    Number(f64),
    Pi,
    Name(N),
    Negative(Box<Node<N>>),
    Binary(char, Box<Node<N>>, Box<Node<N>>),
    Call(Function, Box<Node<N>>),
}

/// What a name stands for once a formula is bound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Term {
    Predictor(usize),
    Parameter(usize),
}

// ---- Reading -------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Number(f64),
    Word(String),
    Quoted(String),
    Op(char),
    End,
}

fn word_start(c: char) -> bool {
    c == '_' || (c.is_alphabetic() && !c.is_numeric())
}

fn word_part(c: char) -> bool {
    c == '_' || c.is_alphanumeric()
}

/// The length of the number at the start of `chars`: digits with a point and an exponent.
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

fn tokenize(text: &str) -> Outcome<Vec<(Token, usize)>> {
    let chars: Vec<char> = text.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0;
    let mut depth = 0usize;
    while i < chars.len() {
        let c = chars[i];
        let place = i + 1;
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if tokens.len() >= MOST_TOKENS {
            return fail(ExpressionErrorCode::TooComplex, place, "");
        }
        let number = number_length(&chars[i..]);
        if number > 0 {
            let digits: String = chars[i..i + number].iter().collect();
            match digits.parse::<f64>() {
                Ok(value) if value.is_finite() => tokens.push((Token::Number(value), place)),
                _ => return fail(ExpressionErrorCode::Unexpected, place, &digits),
            }
            i += number;
            continue;
        }
        if c == '\'' {
            let mut value = String::new();
            let mut j = i + 1;
            loop {
                match chars.get(j) {
                    None => return fail(ExpressionErrorCode::Unterminated, place, ""),
                    Some('\'') if chars.get(j + 1) == Some(&'\'') => {
                        value.push('\'');
                        j += 2;
                    }
                    Some('\'') => break,
                    Some(&other) => {
                        value.push(other);
                        j += 1;
                    }
                }
            }
            tokens.push((Token::Quoted(value), place));
            i = j + 1;
            continue;
        }
        if word_start(c) {
            let length = 1 + chars[i + 1..].iter().take_while(|c| word_part(**c)).count();
            tokens.push((Token::Word(chars[i..i + length].iter().collect()), place));
            i += length;
            continue;
        }
        let op = match c {
            '*' if chars.get(i + 1) == Some(&'*') => {
                i += 1;
                '^'
            }
            // The signs people paste from a page: a minus sign, a times sign, a middle dot, a
            // division sign.
            '−' => '-',
            '×' | '·' => '*',
            '÷' => '/',
            '+' | '-' | '*' | '/' | '^' | '(' | ')' => c,
            '[' => '(',
            ']' => ')',
            other => return fail(ExpressionErrorCode::Unexpected, place, &other.to_string()),
        };
        if op == '(' {
            depth += 1;
            if depth > MOST_NESTING {
                return fail(ExpressionErrorCode::TooComplex, place, "");
            }
        } else if op == ')' {
            depth = depth.saturating_sub(1);
        }
        tokens.push((Token::Op(op), place));
        i += 1;
    }
    if tokens.is_empty() {
        return fail(ExpressionErrorCode::Empty, 1, "");
    }
    tokens.push((Token::End, chars.len() + 1));
    Ok(tokens)
}

struct Parser {
    tokens: Vec<(Token, usize)>,
    i: usize,
}

type Raw = Node<String>;

impl Parser {
    fn peek(&self) -> &Token {
        &self.tokens[self.i].0
    }

    fn place(&self) -> usize {
        self.tokens[self.i].1
    }

    fn op(&self, ops: &[char]) -> Option<char> {
        match self.peek() {
            Token::Op(op) if ops.contains(op) => Some(*op),
            _ => None,
        }
    }

    fn unexpected<T>(&self) -> Outcome<T> {
        let detail = match self.peek() {
            Token::End => return fail(ExpressionErrorCode::UnexpectedEnd, self.place(), ""),
            Token::Number(value) => value.to_string(),
            Token::Word(word) | Token::Quoted(word) => word.clone(),
            Token::Op(op) => op.to_string(),
        };
        fail(ExpressionErrorCode::Unexpected, self.place(), &detail)
    }

    fn additive(&mut self) -> Outcome<Raw> {
        let mut left = self.multiplicative()?;
        while let Some(op) = self.op(&['+', '-']) {
            self.i += 1;
            left = Node::Binary(op, Box::new(left), Box::new(self.multiplicative()?));
        }
        Ok(left)
    }

    fn multiplicative(&mut self) -> Outcome<Raw> {
        let mut left = self.unary()?;
        while let Some(op) = self.op(&['*', '/']) {
            self.i += 1;
            left = Node::Binary(op, Box::new(left), Box::new(self.unary()?));
        }
        Ok(left)
    }

    fn unary(&mut self) -> Outcome<Raw> {
        match self.op(&['-', '+']) {
            Some(op) => {
                self.i += 1;
                let inner = self.unary()?;
                Ok(if op == '-' { Node::Negative(Box::new(inner)) } else { inner })
            }
            None => self.power(),
        }
    }

    fn power(&mut self) -> Outcome<Raw> {
        let base = self.primary()?;
        if self.op(&['^']).is_some() {
            self.i += 1;
            return Ok(Node::Binary('^', Box::new(base), Box::new(self.unary()?)));
        }
        Ok(base)
    }

    /// What stands between parentheses, once the first has been read at `open`.
    fn inside(&mut self, open: usize) -> Outcome<Raw> {
        let inner = self.additive()?;
        if self.op(&[')']).is_none() {
            return if *self.peek() == Token::End { fail(ExpressionErrorCode::Unclosed, open, "(") } else { self.unexpected() };
        }
        self.i += 1;
        Ok(inner)
    }

    fn primary(&mut self) -> Outcome<Raw> {
        let (token, place) = self.tokens[self.i].clone();
        match token {
            Token::Number(value) => {
                self.i += 1;
                Ok(Node::Number(value))
            }
            Token::Quoted(name) if !name.trim().is_empty() => {
                self.i += 1;
                Ok(Node::Name(name.trim().to_owned()))
            }
            Token::Word(word) => {
                self.i += 1;
                if self.op(&['(']).is_none() {
                    return Ok(Node::Name(word));
                }
                let upper = word.to_uppercase();
                let open = self.place();
                self.i += 1;
                if upper == "PI" {
                    return if self.op(&[')']).is_some() {
                        self.i += 1;
                        Ok(Node::Pi)
                    } else {
                        fail(ExpressionErrorCode::Arguments, place, &word)
                    };
                }
                let Some((_, function)) = FUNCTIONS.iter().find(|(name, _)| *name == upper) else {
                    return fail(ExpressionErrorCode::UnknownFunction, place, &word);
                };
                if self.op(&[')']).is_some() {
                    return fail(ExpressionErrorCode::Arguments, place, &word);
                }
                Ok(Node::Call(*function, Box::new(self.inside(open)?)))
            }
            Token::Op('(') => {
                self.i += 1;
                self.inside(place)
            }
            _ => self.unexpected(),
        }
    }
}

/// A formula read but not yet told which of its names are predictors.
#[derive(Clone, Debug, PartialEq)]
pub struct Formula {
    tree: Raw,
}

impl Formula {
    pub fn parse(text: &str) -> Outcome<Formula> {
        let mut parser = Parser { tokens: tokenize(text)?, i: 0 };
        let tree = parser.additive()?;
        if *parser.peek() != Token::End {
            return parser.unexpected();
        }
        Ok(Formula { tree })
    }

    /// Its names in the order they appear, each as first written; `pi` is not one.
    pub fn names(&self) -> Vec<String> {
        fn walk(node: &Raw, out: &mut Vec<String>) {
            match node {
                Node::Name(name) => {
                    if !out.iter().any(|known| same(known, name)) {
                        out.push(name.clone());
                    }
                }
                Node::Negative(a) | Node::Call(_, a) => walk(a, out),
                Node::Binary(_, a, b) => {
                    walk(a, out);
                    walk(b, out);
                }
                Node::Number(_) | Node::Pi => {}
            }
        }
        let mut out = Vec::new();
        walk(&self.tree, &mut out);
        out
    }

    /// The formula with each predictor's names standing for it (its own and any other, such as
    /// `x`, ignoring case) and every name left a parameter, in the order they appear.
    pub fn bind(&self, predictors: &[Vec<String>]) -> Expression {
        let place = |name: &str| predictors.iter().position(|names| names.iter().any(|known| same(known, name)));
        let parameters: Vec<String> =
            self.names().into_iter().filter(|name| place(name).is_none() && !name.eq_ignore_ascii_case("pi")).collect();
        fn walk(node: &Raw, term: &dyn Fn(&str) -> Option<Term>) -> Node<Term> {
            match node {
                Node::Number(value) => Node::Number(*value),
                Node::Pi => Node::Pi,
                Node::Name(name) => term(name).map_or(Node::Pi, Node::Name),
                Node::Negative(a) => Node::Negative(Box::new(walk(a, term))),
                Node::Call(f, a) => Node::Call(*f, Box::new(walk(a, term))),
                Node::Binary(op, a, b) => Node::Binary(*op, Box::new(walk(a, term)), Box::new(walk(b, term))),
            }
        }
        let tree = walk(&self.tree, &|name| {
            place(name).map(Term::Predictor).or_else(|| parameters.iter().position(|known| same(known, name)).map(Term::Parameter))
        });
        Expression::new(tree, predictors.len(), parameters)
    }
}

fn same(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

// ---- Evaluating ------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
enum Op {
    Number(f64),
    Pi,
    Predictor(usize),
    Parameter(usize),
    Negative,
    Binary(char),
    Call(Function),
}

/// A formula of predictors and parameters.
#[derive(Clone, Debug)]
pub struct Expression {
    pub tree: Node<Term>,
    pub predictors: usize,
    /// The parameters' names, in the order they appear.
    pub parameters: Vec<String>,
    ops: Vec<Op>,
    /// The most values its evaluation keeps at once.
    depth: usize,
}

/// How far to differentiate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Order {
    Value,
    Gradient,
    Hessian,
}

/// The working memory of one evaluation: a stack of values with their derivatives.
pub struct Jet<R> {
    values: Vec<R>,
    gradients: Vec<R>,
    hessians: Vec<R>,
    varies: Vec<bool>,
    p: usize,
}

impl<R: Real> Jet<R> {
    pub fn new(expression: &Expression) -> Jet<R> {
        let (p, depth) = (expression.parameters.len(), expression.depth.max(1));
        Jet {
            values: vec![R::zero(); depth],
            gradients: vec![R::zero(); depth * p],
            hessians: vec![R::zero(); depth * p * p],
            varies: vec![false; depth],
            p,
        }
    }

    /// The value of the last evaluation.
    pub fn value(&self) -> R {
        self.values[0]
    }

    /// Its first derivatives by each parameter.
    pub fn gradient(&self) -> &[R] {
        &self.gradients[..self.p]
    }

    /// Its second derivatives, by rows.
    pub fn hessian(&self) -> &[R] {
        &self.hessians[..self.p * self.p]
    }
}

/// a·b, 0 when b is: a derivative that is infinite at a point where nothing moves is no change.
fn times<R: Real>(a: R, b: R) -> R {
    if b.is_zero() { b } else { a * b }
}

impl Expression {
    fn new(tree: Node<Term>, predictors: usize, parameters: Vec<String>) -> Expression {
        fn walk(node: &Node<Term>, ops: &mut Vec<Op>, held: usize, most: &mut usize) {
            *most = (*most).max(held + 1);
            match node {
                Node::Number(value) => ops.push(Op::Number(*value)),
                Node::Pi => ops.push(Op::Pi),
                Node::Name(Term::Predictor(k)) => ops.push(Op::Predictor(*k)),
                Node::Name(Term::Parameter(k)) => ops.push(Op::Parameter(*k)),
                Node::Negative(a) => {
                    walk(a, ops, held, most);
                    ops.push(Op::Negative);
                }
                Node::Call(f, a) => {
                    walk(a, ops, held, most);
                    ops.push(Op::Call(*f));
                }
                Node::Binary(op, a, b) => {
                    walk(a, ops, held, most);
                    walk(b, ops, held + 1, most);
                    ops.push(Op::Binary(*op));
                }
            }
        }
        let (mut ops, mut depth) = (Vec::new(), 0);
        walk(&tree, &mut ops, 0, &mut depth);
        Expression { tree, predictors, parameters, ops, depth }
    }

    /// The formula at one row of the predictors, with its derivatives up to `order` left in `jet`.
    /// Where it is undefined (the logarithm of a negative number, a division by 0) the value is
    /// not finite.
    pub fn evaluate<R: Real>(&self, row: &[R], parameters: &[R], order: Order, jet: &mut Jet<R>) {
        let p = jet.p;
        let (first, second) = (order >= Order::Gradient, order == Order::Hessian);
        let mut top = 0;
        for op in &self.ops {
            match op {
                Op::Number(value) => {
                    jet.values[top] = R::written(*value);
                    jet.varies[top] = false;
                    top += 1;
                }
                Op::Pi => {
                    jet.values[top] = R::round(crate::double_double::Dd { hi: std::f64::consts::PI, lo: 1.2246467991473532e-16 });
                    jet.varies[top] = false;
                    top += 1;
                }
                Op::Predictor(k) => {
                    jet.values[top] = row[*k];
                    jet.varies[top] = false;
                    top += 1;
                }
                Op::Parameter(k) => {
                    jet.values[top] = parameters[*k];
                    jet.varies[top] = true;
                    if first {
                        jet.gradients[top * p..(top + 1) * p].fill(R::zero());
                        jet.gradients[top * p + k] = R::of(1.0);
                    }
                    if second {
                        jet.hessians[top * p * p..(top + 1) * p * p].fill(R::zero());
                    }
                    top += 1;
                }
                Op::Negative => {
                    let at = top - 1;
                    jet.values[at] = -jet.values[at];
                    if first && jet.varies[at] {
                        for g in &mut jet.gradients[at * p..(at + 1) * p] {
                            *g = -*g;
                        }
                        if second {
                            for h in &mut jet.hessians[at * p * p..(at + 1) * p * p] {
                                *h = -*h;
                            }
                        }
                    }
                }
                Op::Call(function) => {
                    let at = top - 1;
                    let u = jet.values[at];
                    let (value, slope, bend) = derivatives(*function, u, first && jet.varies[at], second && jet.varies[at]);
                    jet.chain(at, value, slope, bend, first, second);
                }
                Op::Binary(op) => {
                    top -= 1;
                    jet.binary(*op, top - 1, first, second);
                }
            }
        }
    }

    /// Which pairs of parameters' second derivatives can be other than 0, as a bit mask a
    /// parameter: a set of parameters none of whose pairs can is one the curve is linear in once
    /// the others are fixed.
    fn curvature(&self) -> Vec<u32> {
        let p = self.parameters.len();
        // Each value's parameters and its pairs.
        let mut stack: Vec<(u32, Vec<u32>)> = Vec::new();
        let cross = |pairs: &mut [u32], a: u32, b: u32| {
            for (k, row) in pairs.iter_mut().enumerate() {
                if a >> k & 1 == 1 {
                    *row |= b;
                }
                if b >> k & 1 == 1 {
                    *row |= a;
                }
            }
        };
        for op in &self.ops {
            match op {
                Op::Number(_) | Op::Pi | Op::Predictor(_) => stack.push((0, vec![0; p])),
                Op::Parameter(k) => stack.push((1 << k, vec![0; p])),
                Op::Negative => {}
                Op::Call(_) => {
                    if let Some((own, pairs)) = stack.last_mut() {
                        cross(pairs, *own, *own);
                    }
                }
                Op::Binary(op) => {
                    let (Some((b, below)), Some((a, mut pairs))) = (stack.pop(), stack.pop()) else {
                        return Vec::new();
                    };
                    for (row, other) in pairs.iter_mut().zip(below) {
                        *row |= other;
                    }
                    match op {
                        '*' => cross(&mut pairs, a, b),
                        '/' => {
                            cross(&mut pairs, a, b);
                            cross(&mut pairs, b, b);
                        }
                        '^' => cross(&mut pairs, a | b, a | b),
                        _ => {}
                    }
                    stack.push((a | b, pairs));
                }
            }
        }
        stack.pop().map(|(_, pairs)| pairs).unwrap_or_default()
    }

    /// The parameters the curve is linear in once the others are fixed: as many as fit, taken in
    /// order.
    pub fn linear_parameters(&self) -> Vec<bool> {
        let pairs = self.curvature();
        let mut chosen = 0u32;
        (0..self.parameters.len())
            .map(|k| {
                let free = pairs[k] >> k & 1 == 0 && pairs[k] & chosen == 0;
                if free {
                    chosen |= 1 << k;
                }
                free
            })
            .collect()
    }

    /// Whether the formula mentions this predictor.
    pub fn uses(&self, predictor: usize) -> bool {
        self.ops.iter().any(|op| matches!(op, Op::Predictor(k) if *k == predictor))
    }
}

/// A function's value at u, its first derivative and its second (0 where not asked for).
fn derivatives<R: Real>(function: Function, u: R, first: bool, second: bool) -> (R, R, R) {
    let (one, two, zero) = (R::of(1.0), R::of(2.0), R::zero());
    let value = match function {
        Function::Exp => u.exp(),
        Function::Ln => u.ln(),
        Function::Log10 => u.log10(),
        Function::Sqrt => u.sqrt(),
        Function::Abs => {
            if u.value() < 0.0 {
                -u
            } else {
                u
            }
        }
        Function::Sin => u.sin(),
        Function::Cos => u.cos(),
        Function::Tan => u.sin() / u.cos(),
        Function::Asin => u.asin(),
        Function::Acos => u.acos(),
        Function::Atan => u.atan(),
        Function::Sinh => u.sinh(),
        Function::Cosh => u.cosh(),
        Function::Tanh => u.tanh(),
    };
    if !first {
        return (value, zero, zero);
    }
    let slope = match function {
        Function::Exp => value,
        Function::Ln => one / u,
        Function::Log10 => one / (u * R::of(10.0).ln()),
        Function::Sqrt => one / (two * value),
        Function::Abs => R::of(if u.value() < 0.0 { -1.0 } else { 1.0 }),
        Function::Sin => u.cos(),
        Function::Cos => -u.sin(),
        Function::Tan => one + value * value,
        Function::Asin => one / ((one - u) * (one + u)).sqrt(),
        Function::Acos => -(one / ((one - u) * (one + u)).sqrt()),
        Function::Atan => one / (one + u * u),
        Function::Sinh => u.cosh(),
        Function::Cosh => u.sinh(),
        Function::Tanh => (one - value) * (one + value),
    };
    if !second {
        return (value, slope, zero);
    }
    let bend = match function {
        Function::Exp => value,
        Function::Ln | Function::Log10 => -(slope / u),
        Function::Sqrt => -(slope / (two * u)),
        Function::Abs => zero,
        Function::Sin | Function::Cos => -value,
        Function::Tan => two * value * slope,
        Function::Asin | Function::Acos => u * slope / ((one - u) * (one + u)),
        Function::Atan => -(two * u * slope * slope),
        Function::Sinh | Function::Cosh => value,
        Function::Tanh => -(two * value * slope),
    };
    (value, slope, bend)
}

impl<R: Real> Jet<R> {
    /// f(u) from u at `at`: g = f'·uᵢ and h = f''·uᵢuⱼ + f'·uᵢⱼ.
    fn chain(&mut self, at: usize, value: R, slope: R, bend: R, first: bool, second: bool) {
        let p = self.p;
        self.values[at] = value;
        if !first || !self.varies[at] {
            return;
        }
        let gradient = &mut self.gradients[at * p..(at + 1) * p];
        if second {
            let hessian = &mut self.hessians[at * p * p..(at + 1) * p * p];
            for i in 0..p {
                for j in 0..p {
                    let h = hessian[i * p + j];
                    hessian[i * p + j] = times(bend, gradient[i] * gradient[j]) + times(slope, h);
                }
            }
        }
        for g in gradient {
            *g = times(slope, *g);
        }
    }

    /// The operation on the values at `at` and at + 1, left at `at`.
    fn binary(&mut self, op: char, at: usize, first: bool, second: bool) {
        let p = self.p;
        let (a, b) = (self.values[at], self.values[at + 1]);
        let (va, vb) = (self.varies[at], self.varies[at + 1]);
        let value = match op {
            '+' => a + b,
            '-' => a - b,
            '*' => a * b,
            '/' => a / b,
            _ => a.power(b),
        };
        if op == '^' && !vb {
            // A fixed power: its derivatives as a function's.
            let one = R::of(1.0);
            let (slope, bend) = if first && va {
                let slope = times(b, a.power(b - one));
                let factor = b * (b - one);
                (slope, if second && !factor.is_zero() { factor * a.power(b - one - one) } else { R::zero() })
            } else {
                (R::zero(), R::zero())
            };
            self.chain(at, value, slope, bend, first, second);
            return;
        }
        self.values[at] = value;
        self.varies[at] = va || vb;
        if !first || !(va || vb) {
            return;
        }
        let zero = R::zero();
        let (left, right) = self.gradients.split_at_mut((at + 1) * p);
        let (ga, gb) = (&mut left[at * p..], &mut right[..p]);
        if !va {
            ga.fill(zero);
        }
        if !vb {
            gb.fill(zero);
        }
        let (ha, hb) = if second {
            let (left, right) = self.hessians.split_at_mut((at + 1) * p * p);
            let (ha, hb) = (&mut left[at * p * p..], &mut right[..p * p]);
            if !va {
                ha.fill(zero);
            }
            if !vb {
                hb.fill(zero);
            }
            (ha, hb)
        } else {
            (&mut [] as &mut [R], &mut [] as &mut [R])
        };
        match op {
            '+' | '-' => {
                let sign = |x: R| if op == '-' { -x } else { x };
                for (x, y) in ga.iter_mut().zip(gb.iter()) {
                    *x = *x + sign(*y);
                }
                for (x, y) in ha.iter_mut().zip(hb.iter()) {
                    *x = *x + sign(*y);
                }
            }
            '*' => {
                if second {
                    for i in 0..p {
                        for j in 0..p {
                            let k = i * p + j;
                            ha[k] = ha[k] * b + ga[i] * gb[j] + ga[j] * gb[i] + a * hb[k];
                        }
                    }
                }
                for (x, y) in ga.iter_mut().zip(gb.iter()) {
                    *x = *x * b + a * *y;
                }
            }
            '/' => {
                for (x, y) in ga.iter_mut().zip(gb.iter()) {
                    *x = (*x - value * *y) / b;
                }
                if second {
                    for i in 0..p {
                        for j in 0..p {
                            let k = i * p + j;
                            ha[k] = (ha[k] - ga[i] * gb[j] - ga[j] * gb[i] - value * hb[k]) / b;
                        }
                    }
                }
            }
            _ => {
                // aᵇ = exp(b ln a), b moving.
                if a.is_zero() && ga.iter().all(|g| g.is_zero()) {
                    // 0ᵇ stays 0 however b moves above 0; below it there is no value at all.
                    ga.fill(zero);
                    ha.fill(zero);
                    return;
                }
                let log = a.ln();
                // The derivatives of b ln a.
                for i in 0..p {
                    for j in 0..p {
                        if second {
                            let k = i * p + j;
                            let (ai, aj) = (ga[i] / a, ga[j] / a);
                            ha[k] = hb[k] * log + gb[i] * aj + gb[j] * ai + b * (ha[k] / a - ai * aj);
                        }
                    }
                }
                for (x, y) in ga.iter_mut().zip(gb.iter()) {
                    *x = *y * log + b * *x / a;
                }
                if second {
                    for i in 0..p {
                        for j in 0..p {
                            let k = i * p + j;
                            ha[k] = value * (ha[k] + ga[i] * ga[j]);
                        }
                    }
                }
                for x in ga.iter_mut() {
                    *x = value * *x;
                }
            }
        }
    }
}

// ---- Writing ---------------------------------------------------------------------------

/// How a formula is written: its names, functions and power sign.
pub struct Style<'a> {
    pub term: &'a dyn Fn(Term) -> String,
    pub python: bool,
}

/// A number as short as it reads back.
fn number_text(value: f64) -> String {
    if value != 0.0 && !(1e-5..1e16).contains(&value.abs()) { format!("{value:e}") } else { format!("{value}") }
}

/// A name as a formula takes it: in quotes unless it is one word.
pub fn quoted(name: &str) -> String {
    let mut chars = name.chars();
    let plain = chars.next().is_some_and(word_start) && chars.all(word_part) && !name.eq_ignore_ascii_case("pi");
    if plain { name.to_owned() } else { format!("'{}'", name.replace('\'', "''")) }
}

impl Node<Term> {
    /// 1 for sums, 2 for products, 3 for a sign, 4 for powers, 5 for what stands on its own.
    fn rank(&self) -> u8 {
        match self {
            Node::Binary('+' | '-', ..) => 1,
            Node::Binary('^', ..) => 4,
            Node::Binary(..) => 2,
            Node::Negative(_) => 3,
            Node::Number(value) if *value < 0.0 => 3,
            _ => 5,
        }
    }

    pub fn write(&self, style: &Style) -> String {
        let wrapped = |node: &Node<Term>, least: u8| {
            let text = node.write(style);
            if node.rank() < least { format!("({text})") } else { text }
        };
        match self {
            Node::Number(value) => number_text(*value),
            Node::Pi => (if style.python { "np.pi" } else { "pi" }).to_owned(),
            Node::Name(term) => (style.term)(*term),
            Node::Negative(a) => format!("-{}", wrapped(a, 2)),
            Node::Call(f, a) => {
                let name = if style.python { format!("np.{}", f.numpy()) } else { f.name().to_owned() };
                format!("{name}({})", a.write(style))
            }
            Node::Binary('^', a, b) => format!("{}{}{}", wrapped(a, 5), if style.python { "**" } else { "^" }, wrapped(b, 3)),
            Node::Binary(op @ ('*' | '/'), a, b) => format!("{}{op}{}", wrapped(a, 2), wrapped(b, 3)),
            Node::Binary(op, a, b) => {
                // a − (b − c), and a + −b in parentheses.
                let least = if *op == '-' || b.rank() == 3 { 2 } else { 1 };
                let right = if b.rank() == 3 { format!("({})", b.write(style)) } else { wrapped(b, least) };
                format!("{} {op} {right}", wrapped(a, 1))
            }
        }
    }
}

fn number(value: f64) -> Node<Term> {
    Node::Number(value)
}

fn is(node: &Node<Term>, value: f64) -> bool {
    matches!(node, Node::Number(own) if *own == value)
}

fn negative(a: Node<Term>) -> Node<Term> {
    match a {
        Node::Number(value) => Node::Number(-value),
        Node::Negative(inner) => *inner,
        other => Node::Negative(Box::new(other)),
    }
}

fn plus(a: Node<Term>, b: Node<Term>) -> Node<Term> {
    if is(&a, 0.0) {
        return b;
    }
    if is(&b, 0.0) {
        return a;
    }
    match b {
        Node::Negative(inner) => minus(a, *inner),
        b => Node::Binary('+', Box::new(a), Box::new(b)),
    }
}

fn minus(a: Node<Term>, b: Node<Term>) -> Node<Term> {
    if is(&b, 0.0) {
        return a;
    }
    if is(&a, 0.0) {
        return negative(b);
    }
    match b {
        Node::Negative(inner) => plus(a, *inner),
        b => Node::Binary('-', Box::new(a), Box::new(b)),
    }
}

fn product(a: Node<Term>, b: Node<Term>) -> Node<Term> {
    if is(&a, 0.0) || is(&b, 0.0) {
        return number(0.0);
    }
    if is(&a, 1.0) {
        return b;
    }
    if is(&b, 1.0) {
        return a;
    }
    match (a, b) {
        (Node::Negative(a), Node::Negative(b)) => product(*a, *b),
        (Node::Negative(a), b) => negative(product(*a, b)),
        (a, Node::Negative(b)) => negative(product(a, *b)),
        (Node::Number(-1.0), b) => negative(b),
        // a·(b·c) as a·b·c, which reads better.
        (a, Node::Binary('*', b, c)) => product(product(a, *b), *c),
        (a, b) => Node::Binary('*', Box::new(a), Box::new(b)),
    }
}

fn quotient(a: Node<Term>, b: Node<Term>) -> Node<Term> {
    if is(&a, 0.0) || is(&b, 1.0) {
        return a;
    }
    match a {
        Node::Negative(a) => negative(quotient(*a, b)),
        a => Node::Binary('/', Box::new(a), Box::new(b)),
    }
}

fn raised(a: Node<Term>, b: Node<Term>) -> Node<Term> {
    if is(&b, 1.0) {
        return a;
    }
    if is(&b, 0.0) {
        return number(1.0);
    }
    Node::Binary('^', Box::new(a), Box::new(b))
}

fn call(f: Function, a: Node<Term>) -> Node<Term> {
    Node::Call(f, Box::new(a))
}

impl Expression {
    /// The formula's derivative by one parameter, as a formula.
    pub fn derivative(&self, parameter: usize) -> Node<Term> {
        fn varies(node: &Node<Term>, k: usize) -> bool {
            match node {
                Node::Name(Term::Parameter(own)) => *own == k,
                Node::Number(_) | Node::Pi | Node::Name(_) => false,
                Node::Negative(a) | Node::Call(_, a) => varies(a, k),
                Node::Binary(_, a, b) => varies(a, k) || varies(b, k),
            }
        }
        fn walk(node: &Node<Term>, k: usize) -> Node<Term> {
            if !varies(node, k) {
                return number(0.0);
            }
            match node {
                Node::Name(_) => number(1.0),
                Node::Number(_) | Node::Pi => number(0.0),
                Node::Negative(a) => negative(walk(a, k)),
                Node::Call(f, u) => {
                    let inner = walk(u, k);
                    let u = (**u).clone();
                    let one = || number(1.0);
                    match f {
                        Function::Exp => product(inner, call(Function::Exp, u)),
                        Function::Ln => quotient(inner, u),
                        Function::Log10 => quotient(inner, product(u, call(Function::Ln, number(10.0)))),
                        Function::Sqrt => quotient(inner, product(number(2.0), call(Function::Sqrt, u))),
                        Function::Abs => quotient(product(inner, u.clone()), call(Function::Abs, u)),
                        Function::Sin => product(inner, call(Function::Cos, u)),
                        Function::Cos => negative(product(inner, call(Function::Sin, u))),
                        Function::Tan => quotient(inner, raised(call(Function::Cos, u), number(2.0))),
                        Function::Asin => quotient(inner, call(Function::Sqrt, minus(one(), raised(u, number(2.0))))),
                        Function::Acos => negative(quotient(inner, call(Function::Sqrt, minus(one(), raised(u, number(2.0)))))),
                        Function::Atan => quotient(inner, plus(one(), raised(u, number(2.0)))),
                        Function::Sinh => product(inner, call(Function::Cosh, u)),
                        Function::Cosh => product(inner, call(Function::Sinh, u)),
                        Function::Tanh => quotient(inner, raised(call(Function::Cosh, u), number(2.0))),
                    }
                }
                Node::Binary(op, a, b) => {
                    let (da, db) = (walk(a, k), walk(b, k));
                    let (a, b) = ((**a).clone(), (**b).clone());
                    match op {
                        '+' => plus(da, db),
                        '-' => minus(da, db),
                        '*' => plus(product(da, b), product(a, db)),
                        '/' if is(&db, 0.0) => quotient(da, b),
                        '/' if is(&da, 0.0) => negative(quotient(product(a, db), raised(b, number(2.0)))),
                        '/' => quotient(minus(product(da, b.clone()), product(a, db)), raised(b, number(2.0))),
                        _ if is(&db, 0.0) => {
                            let less = match &b {
                                Node::Number(value) => number(value - 1.0),
                                other => minus(other.clone(), number(1.0)),
                            };
                            product(product(b, raised(a, less)), da)
                        }
                        _ => {
                            let power = raised(a.clone(), b.clone());
                            let moving = product(db, call(Function::Ln, a.clone()));
                            product(power, plus(moving, quotient(product(b, da), a)))
                        }
                    }
                }
            }
        }
        walk(&self.tree, parameter)
    }

    /// The formula in StatLab's own grammar, with these names for the predictors and parameters.
    pub fn text(&self, predictors: &[String], parameters: &[String]) -> String {
        let term = |term: Term| match term {
            Term::Predictor(k) => quoted(&predictors[k]),
            Term::Parameter(k) => parameters.get(k).cloned().unwrap_or_default(),
        };
        self.tree.write(&Style { term: &term, python: false })
    }
}

/// How many rows are worked at once.
pub const BLOCK: usize = 128;

/// The working memory of a formula worked on up to [`BLOCK`] rows at once, in doubles: a stack of
/// values with their first derivatives, each a run of the rows.
pub struct Block {
    values: Vec<f64>,
    gradients: Vec<f64>,
    varies: Vec<bool>,
    p: usize,
}

impl Block {
    pub fn new(expression: &Expression) -> Block {
        let (p, depth) = (expression.parameters.len(), expression.depth.max(1));
        Block { values: vec![0.0; depth * BLOCK], gradients: vec![0.0; depth * p * BLOCK], varies: vec![false; depth], p }
    }

    /// The last rows' values.
    pub fn values(&self) -> &[f64] {
        &self.values[..BLOCK]
    }

    /// Their derivatives by one parameter.
    pub fn gradient(&self, k: usize) -> &[f64] {
        &self.gradients[k * BLOCK..(k + 1) * BLOCK]
    }
}

impl Expression {
    /// What `evaluate` gives in doubles for the value, and the gradient when `first`, bit for bit,
    /// at every one of up to [`BLOCK`] rows: an operation over all of them at a time, which takes a
    /// fraction of the time over many rows.
    pub fn evaluate_block(&self, rows: &[Vec<f64>], parameters: &[f64], first: bool, block: &mut Block) {
        let (p, n) = (block.p, rows.len());
        let mut top = 0;
        for op in &self.ops {
            let run = top * BLOCK..top * BLOCK + n;
            match op {
                Op::Number(value) => {
                    block.values[run].fill(*value);
                    block.varies[top] = false;
                    top += 1;
                }
                Op::Pi => {
                    block.values[run].fill(std::f64::consts::PI);
                    block.varies[top] = false;
                    top += 1;
                }
                Op::Predictor(k) => {
                    for (v, row) in block.values[run].iter_mut().zip(rows) {
                        *v = row[*k];
                    }
                    block.varies[top] = false;
                    top += 1;
                }
                Op::Parameter(k) => {
                    block.values[run].fill(parameters[*k]);
                    block.varies[top] = true;
                    if first {
                        let own = &mut block.gradients[top * p * BLOCK..(top + 1) * p * BLOCK];
                        own.fill(0.0);
                        own[k * BLOCK..(k + 1) * BLOCK].fill(1.0);
                    }
                    top += 1;
                }
                Op::Negative => {
                    let at = top - 1;
                    for v in &mut block.values[at * BLOCK..at * BLOCK + n] {
                        *v = -*v;
                    }
                    if first && block.varies[at] {
                        for g in &mut block.gradients[at * p * BLOCK..(at + 1) * p * BLOCK] {
                            *g = -*g;
                        }
                    }
                }
                Op::Call(function) => {
                    let at = top - 1;
                    let moves = first && block.varies[at];
                    let mut slopes = [0.0; BLOCK];
                    for (v, slope) in block.values[at * BLOCK..at * BLOCK + n].iter_mut().zip(&mut slopes) {
                        (*v, *slope, _) = derivatives(*function, *v, moves, false);
                    }
                    if moves {
                        block.chain(at, &slopes);
                    }
                }
                Op::Binary(op) => {
                    top -= 1;
                    block.binary(*op, top - 1, first, n);
                }
            }
        }
    }
}

impl Block {
    fn chain(&mut self, at: usize, slopes: &[f64; BLOCK]) {
        for own in self.gradients[at * self.p * BLOCK..(at + 1) * self.p * BLOCK].chunks_exact_mut(BLOCK) {
            for (g, slope) in own.iter_mut().zip(slopes) {
                *g = times(*slope, *g);
            }
        }
    }

    /// The operation on the values at `at` and at + 1, left at `at`, as `Jet::binary`.
    fn binary(&mut self, op: char, at: usize, first: bool, n: usize) {
        let p = self.p;
        let (left, right) = self.values.split_at_mut((at + 1) * BLOCK);
        let (a, b) = (&mut left[at * BLOCK..at * BLOCK + n], &right[..n]);
        let (va, vb) = (self.varies[at], self.varies[at + 1]);
        // The first operand as it was, and the result.
        let mut before = [0.0; BLOCK];
        before[..n].copy_from_slice(a);
        for (a, b) in a.iter_mut().zip(b) {
            *a = match op {
                '+' => *a + b,
                '-' => *a - b,
                '*' => *a * b,
                '/' => *a / b,
                _ => a.power(*b),
            };
        }
        self.varies[at] = va || vb;
        if !first || !(va || vb) {
            return;
        }
        if op == '^' && !vb {
            let mut slopes = [0.0; BLOCK];
            for ((slope, a), b) in slopes.iter_mut().zip(&before[..n]).zip(b) {
                *slope = times(*b, a.power(b - 1.0));
            }
            self.chain(at, &slopes);
            return;
        }
        let (left, right) = self.gradients.split_at_mut((at + 1) * p * BLOCK);
        let (ga, gb) = (&mut left[at * p * BLOCK..], &mut right[..p * BLOCK]);
        if !va {
            ga.fill(0.0);
        }
        if !vb {
            gb.fill(0.0);
        }
        // Where a power is 0 and stays 0 however its exponent moves.
        let still: Vec<bool> =
            if op == '^' { (0..n).map(|i| before[i] == 0.0 && (0..p).all(|k| ga[k * BLOCK + i] == 0.0)).collect() } else { Vec::new() };
        for (ga, gb) in ga.chunks_exact_mut(BLOCK).zip(gb.chunks_exact(BLOCK)) {
            let rows = ga.iter_mut().zip(gb).zip(&before[..n]).zip(b).zip(a.iter());
            match op {
                '+' => rows.for_each(|((((x, y), _), _), _)| *x += y),
                '-' => rows.for_each(|((((x, y), _), _), _)| *x += -y),
                '*' => rows.for_each(|((((x, y), a), b), _)| *x = *x * b + a * y),
                '/' => rows.for_each(|((((x, y), _), b), value)| *x = (*x - value * y) / b),
                _ => {
                    for (((((x, y), a), b), value), still) in rows.zip(&still) {
                        *x = if *still { 0.0 } else { value * (*y * Real::ln(*a) + b * *x / a) };
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::double_double::Dd;

    #[test]
    fn a_block_of_rows_is_each_row_bit_for_bit() {
        let formulas = [
            "a",
            "x",
            "-a*x",
            "a + b*x - c*x^2",
            "a*(1 - exp(-b*x))",
            "a + (b - a)/(1 + exp(-(x - c)/d))",
            "a*x^b",
            "a*x^b/(c^b + x^b)",
            "a^x + 2^b",
            "(a*x)^(b*x)",
            "0^a + (a - a)^b",
            "ln(a*x) + log(b) + sqrt(x - c)",
            "a*sin(b*x) + cos(c) - tan(x/d)",
            "abs(a - x)*atan(b*x) + asin(x/9) + acos(a/99)",
            "sinh(a/9) + cosh(x/9)*tanh(b*x)",
            "pi*a - (x - 2)^3 + 1/(a - x)",
            "(a - x)^0.5",
        ];
        let rows: Vec<Vec<f64>> = (0..BLOCK).map(|i| vec![[0.0, -1.5, 1.0, 2.0][i % 4] + (i / 4) as f64 * 0.37]).collect();
        for text in formulas {
            let expression = curve(text);
            for theta in [[1.7, 0.6, 2.9, 0.8], [0.0, -1.3, 0.5, 3.0]] {
                let theta = &theta[..expression.parameters.len()];
                let (mut block, mut jet) = (Block::new(&expression), Jet::new(&expression));
                for (first, held) in [(true, BLOCK), (false, 5), (true, 7)] {
                    expression.evaluate_block(&rows[..held], theta, first, &mut block);
                    for (i, row) in rows[..held].iter().enumerate() {
                        expression.evaluate(row, theta, if first { Order::Gradient } else { Order::Value }, &mut jet);
                        let same = |a: f64, b: f64| a.to_bits() == b.to_bits() || a.is_nan() && b.is_nan();
                        assert!(same(block.values()[i], jet.value()), "{text} at {row:?}");
                        for (k, g) in jet.gradient().iter().enumerate().filter(|_| first && jet.varies[0]) {
                            assert!(same(block.gradient(k)[i], *g), "{text} at {row:?}: {} and {g}", block.gradient(k)[i]);
                        }
                    }
                }
            }
        }
    }

    fn curve(text: &str) -> Expression {
        Formula::parse(text).unwrap().bind(&[vec!["x".to_owned()]])
    }

    fn value(text: &str, x: f64, parameters: &[f64]) -> f64 {
        let expression = curve(text);
        let mut jet = Jet::new(&expression);
        expression.evaluate(&[x], parameters, Order::Value, &mut jet);
        jet.value()
    }

    #[test]
    fn reads_the_formula_language() {
        assert_eq!(value("-2^2", 0.0, &[]), -4.0);
        assert_eq!(value("2^3^2", 0.0, &[]), 512.0);
        assert_eq!(value("2**-1 + .5e1*(x − 1)", 3.0, &[]), 10.5);
        assert_eq!(value("a*EXP(-b*X)+Pi()*0", 0.0, &[3.0, 1.0]), 3.0);
        assert_eq!(value("1 - -2", 0.0, &[]), 3.0);
        assert_eq!(value("10/2/5", 0.0, &[]), 1.0);
        let named = Formula::parse("θ1*'Cure time'/(θ2 + 'cure TIME')").unwrap();
        assert_eq!(named.names(), ["θ1", "Cure time", "θ2"]);
        let bound = named.bind(&[vec!["Cure time".to_owned()]]);
        assert_eq!(bound.parameters, ["θ1", "θ2"]);
        assert_eq!(bound.text(&["Cure time".to_owned()], &bound.parameters), "θ1*'Cure time'/(θ2 + 'Cure time')");
    }

    #[test]
    fn says_what_is_wrong() {
        use ExpressionErrorCode::*;
        for (text, code, detail) in [
            ("  ", Empty, ""),
            ("a*", UnexpectedEnd, ""),
            ("a*(x + 1", Unclosed, "("),
            ("a x", Unexpected, "x"),
            ("a # x", Unexpected, "#"),
            ("sine(x)", UnknownFunction, "sine"),
            ("exp()", Arguments, "exp"),
            ("'a*x", Unterminated, ""),
            ("a = x", Unexpected, "="),
            ("mean(x)", UnknownFunction, "mean"),
            ("a*x)", Unexpected, ")"),
            ("1e999*x", Unexpected, "1e999"),
        ] {
            let error = Formula::parse(text).unwrap_err();
            assert_eq!((error.code, error.detail.as_str()), (code, detail), "{text}");
        }
        assert_eq!(Formula::parse(&"(".repeat(5000)).unwrap_err().code, TooComplex);
        assert_eq!(Formula::parse(&"x+".repeat(5000)).unwrap_err().code, TooComplex);
        // Signs in a row nest too.
        assert_eq!(Formula::parse(&"-".repeat(5000)).unwrap_err().code, TooComplex);
    }

    const CURVES: [(&str, &[f64]); 18] = [
        ("a*(1 - exp(-b*x))", &[2.5, 0.4]),
        ("a*x/(b + x)", &[3.0, 1.7]),
        ("a + b*x^c", &[1.0, 0.3, 1.4]),
        ("(a + b*x + c*x^2)/(1 + d*x)", &[1.0, 0.5, 0.2, 0.7]),
        ("a/(1 + exp(b - c*x))^(1/d)", &[5.0, 1.2, 0.8, 1.3]),
        ("a - b*x - atan(c/(x - d))/pi", &[0.2, 0.01, 1.5, -4.0]),
        ("a*sin(b*x + c)*cos(b*x)", &[1.1, 0.8, 0.3]),
        ("(b/c)*exp(-(x - a)^2/(2*c^2))", &[1.5, 2.0, 0.9]),
        ("ln(a + b*x) + log10(c*x)", &[1.0, 2.0, 3.0]),
        ("sqrt(a*x + b) - abs(c - x)", &[1.0, 0.4, 3.0]),
        ("tan(a*x) + asin(b/x) - acos(c/x)", &[0.3, 0.5, 0.7]),
        ("sinh(a*x) + b*cosh(a*x) - tanh(c*x)", &[0.4, 0.3, 0.6]),
        ("a^b*x^(-c)", &[1.3, 0.7, 0.9]),
        ("a*exp(b/(x + c))", &[0.5, 2.0, 1.1]),
        ("a*b^x", &[1.4, 0.8]),
        ("(x + a)^b*c", &[0.5, 1.6, 2.0]),
        ("-a/(b - x)/c", &[2.0, 7.0, 3.0]),
        ("a - (b - (c - x))", &[2.0, 7.0, 3.0]),
    ];

    /// The derivatives against central differences in double-double, with a step of 10⁻⁸.
    #[test]
    fn differentiates_exactly() {
        for (text, parameters) in CURVES {
            let expression = curve(text);
            let p = parameters.len();
            assert_eq!(expression.parameters.len(), p, "{text}");
            let theta: Vec<Dd> = parameters.iter().map(|&v| Dd::new(v)).collect();
            let mut jet = Jet::new(&expression);
            let x = [Dd::new(1.9)];
            expression.evaluate(&x, &theta, Order::Hessian, &mut jet);
            let (gradient, hessian) = (jet.gradient().to_vec(), jet.hessian().to_vec());
            // The same in doubles.
            let mut plain = Jet::new(&expression);
            expression.evaluate(&[1.9], parameters, Order::Hessian, &mut plain);
            for (a, b) in plain.hessian().iter().zip(&hessian).chain(plain.gradient().iter().zip(&gradient)) {
                assert!((a - b.to_f64()).abs() <= 1e-13 * (1.0 + b.to_f64().abs()), "{text}: {a} {}", b.to_f64());
            }
            let step = Dd::new(1e-8);
            for i in 0..p {
                let mut at = |sign: f64| {
                    let mut moved = theta.clone();
                    moved[i] = moved[i] + step.mul_f64(sign);
                    expression.evaluate(&x, &moved, Order::Gradient, &mut jet);
                    (jet.value(), jet.gradient().to_vec())
                };
                let ((up, g_up), (down, g_down)) = (at(1.0), at(-1.0));
                let slope = (up - down) / step.scale(1);
                assert!((slope - gradient[i]).abs().to_f64() < 1e-13 * (1.0 + slope.abs().to_f64()), "{text} {i}");
                for j in 0..p {
                    let bend = (g_up[j] - g_down[j]) / step.scale(1);
                    assert!((bend - hessian[i * p + j]).abs().to_f64() < 1e-12 * (1.0 + bend.abs().to_f64()), "{text} {i} {j}");
                }
                // The derivative written as a formula gives the same.
                let written = Expression::new(expression.derivative(i), 1, expression.parameters.clone());
                let mut other = Jet::new(&written);
                written.evaluate(&x, &theta, Order::Value, &mut other);
                assert!((other.value() - gradient[i]).abs().to_f64() < 1e-28 * (1.0 + gradient[i].abs().to_f64()), "{text} {i}");
                // And reads back as it was written.
                let names = expression.parameters.clone();
                let text = written.text(&["x".to_owned()], &names);
                let again = Formula::parse(&text).unwrap();
                let mut order: Vec<Dd> = Vec::new();
                let bound = again.bind(&[vec!["x".to_owned()]]);
                for name in &bound.parameters {
                    order.push(theta[names.iter().position(|known| known == name).unwrap()]);
                }
                let mut third = Jet::new(&bound);
                bound.evaluate(&x, &order, Order::Value, &mut third);
                assert!((third.value() - gradient[i]).abs().to_f64() < 1e-28 * (1.0 + gradient[i].abs().to_f64()), "{text}");
            }
        }
    }

    #[test]
    fn keeps_powers_of_nothing() {
        // xᵇ at x = 0 is 0 however b moves, and its derivatives with it.
        let expression = curve("a*x^b");
        let mut jet = Jet::new(&expression);
        expression.evaluate(&[0.0], &[2.0, 0.5], Order::Hessian, &mut jet);
        assert_eq!(jet.value(), 0.0);
        assert!(jet.gradient().iter().chain(jet.hessian()).all(|v| *v == 0.0));
        // √(a·x) at x = 0: the slope is infinite, but nothing moves.
        let expression = curve("(a*x)^0.5");
        let mut jet = Jet::new(&expression);
        expression.evaluate(&[0.0], &[2.0], Order::Hessian, &mut jet);
        assert_eq!((jet.value(), jet.gradient()[0], jet.hessian()[0]), (0.0, 0.0, 0.0));
        assert!(value("ln(a - x)", 2.0, &[1.0]).is_nan());
    }

    #[test]
    fn finds_what_is_linear() {
        for (text, linear) in [
            ("a*(1 - exp(-b*x))", vec![true, false]),
            ("a*exp(-b*x) + c*exp(-d*x) + e", vec![true, false, true, false, true]),
            ("a*x/(b + x)", vec![true, false]),
            ("(a + b*x)/(1 + c*x)", vec![true, true, false]),
            ("a*b*x", vec![true, false]),
            ("a - b*x - atan(c/(x - d))/pi", vec![true, true, false, false]),
            ("a^2*x + b", vec![false, true]),
        ] {
            assert_eq!(curve(text).linear_parameters(), linear, "{text}");
        }
    }

    #[test]
    fn writes_python() {
        let expression = curve("a*(1 - exp(-b*x))^c/pi");
        let python = |node: &Node<Term>| {
            node.write(&Style {
                term: &|term| match term {
                    Term::Predictor(_) => "x".to_owned(),
                    Term::Parameter(k) => format!("t[{k}]"),
                },
                python: true,
            })
        };
        assert_eq!(python(&expression.tree), "t[0]*(1 - np.exp(-t[1]*x))**t[2]/np.pi");
        assert_eq!(python(&expression.derivative(0)), "(1 - np.exp(-t[1]*x))**t[2]/np.pi");
        assert_eq!(python(&curve("a*exp(-b*x)").derivative(1)), "-t[0]*x*np.exp(-t[1]*x)");
    }
}

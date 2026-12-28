//! Seasonal ARMA models by exact Gaussian maximum likelihood (P11, for Stat › Time Series › ARIMA
//! and Forecast with best ARIMA).
//!
//! The model of a series z₁, …, z_n (already differenced) is, in Box and Jenkins's signs,
//!
//! ```text
//! φ(B)·Φ(Bˢ)·(zₜ − μ) = θ(B)·Θ(Bˢ)·aₜ,   φ(B) = 1 − φ₁B − … − φ_pBᵖ,   θ(B) = 1 − θ₁B − … − θ_qB^q
//! ```
//!
//! and the seasonal polynomials alike in Bˢ, with aₜ independent normal shocks of variance σ².
//!
//! **The likelihood.** With σ²·Ω the covariance of z, −2 ln L = n ln(2πσ²) + ln|Ω| + S/σ², S =
//! (z − μ)'Ω⁻¹(z − μ). Both come from the one-step prediction errors eₜ and their variances σ²Vₜ:
//! S = Σeₜ²/Vₜ and ln|Ω| = Σ ln Vₜ. They are worked by the Kalman filter of the model's innovations
//! form (the state holds what the past says of the next m = max(p + sP, q + sQ) values) in the form
//! of Morf, Sidhu and Kailath ("Some new algorithms for recursive estimation in constant, linear,
//! discrete-time systems", IEEE Transactions on Automatic Control 19, 1974), which steps the gain
//! by a vector instead of an m × m covariance, the idea of Mélard's AS 197 (Applied Statistics 33,
//! 1984). For one series the forward and backward variances are equal, so the step is Levinson's:
//! the ratio hₜ/Vₜ is the process's partial autocorrelation at lag t and Vₜ₊₁ = Vₜ − hₜ²/Vₜ. Once the
//! gain has settled past what the arithmetic can tell, the errors follow the model's own recursion.
//! The process's autocovariances come from its autoregressive part's partial autocorrelations
//! (Durbin and Levinson, stepped down and up again) and its moving average part.
//!
//! μ and σ² are taken out in closed form: μ̂ by generalized least squares, from the same filter run
//! on a column of ones, and σ̂² = S/n.
//!
//! **The parameters.** Each polynomial is written by its partial autocorrelations r₁, …, r_k, every
//! |r| below 1 (Barndorff-Nielsen and Schou, "On the parametrization of autoregressive models by
//! partial autocorrelations", Journal of Multivariate Analysis 3, 1973), so a point of the open box
//! is a stationary, invertible model and every such model a point. A moving average may reach the
//! box's face, r = ±1, a root on the unit circle: the likelihood is finite there and often greatest
//! there when the series was differenced once too often. An autoregressive part may not: there the
//! likelihood falls to 0.
//!
//! **The search.** Exact first and second derivatives of the likelihood in r are carried through the
//! whole computation, so the search is Newton's method with the Hessian's eigenvalues taken by
//! their size (which leaves a saddle rather than settling on it), within the box, from several of
//! the best of many starting points. With two terms or more in both parts the likelihood has a narrow
//! peak at each cycle the series happens to hold, where a factor of each part nearly cancels, so the
//! frequencies are scanned too and the best of them started from. A long series with many terms tries
//! fewer starts (`Effort`), counted in values filtered rather than seconds, so that every machine finds
//! the same model. The last steps are taken with the
//! gradient in double-double arithmetic, so the estimates are the likelihood's own optimum to the last
//! digits of a double.
//!
//! The Hessian there is the observed information, whose inverse gives the standard errors.

use std::ops::{Add, Div, Mul, Neg, Sub};

use crate::double_double::Dd;

/// What the likelihood asks of its numbers: doubles for the search, double-doubles for its end.
pub trait Real:
    Copy + Default + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self> + Div<Output = Self> + Neg<Output = Self>
{
    /// The square of the size below which what is left of the gain's change no longer matters.
    const SETTLED: f64;
    fn of(x: f64) -> Self;
    fn get(self) -> f64;
    fn exact(self) -> Dd;
    fn ln(self) -> Self;
}

impl Real for f64 {
    const SETTLED: f64 = 1e-21;
    fn of(x: f64) -> f64 {
        x
    }
    fn get(self) -> f64 {
        self
    }
    fn exact(self) -> Dd {
        Dd::new(self)
    }
    fn ln(self) -> f64 {
        f64::ln(self)
    }
}

impl Real for Dd {
    const SETTLED: f64 = 1e-37;
    fn of(x: f64) -> Dd {
        Dd::new(x)
    }
    fn get(self) -> f64 {
        self.to_f64()
    }
    fn exact(self) -> Dd {
        self
    }
    /// The logarithm of the leading double, corrected for the rest: exact to a double's rounding,
    /// which is all the log-likelihood itself is reported to.
    fn ln(self) -> Dd {
        Dd::new(self.hi.ln()) + Dd::new(self.lo / self.hi)
    }
}

/// The orders of a seasonal ARMA model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Orders {
    pub p: usize,
    /// P, the seasonal autoregressive order.
    pub sp: usize,
    pub q: usize,
    /// Q, the seasonal moving average order.
    pub sq: usize,
    pub period: usize,
}

/// One of the model's four polynomials: where its coefficients start, how many, at what step of lags
/// and on which side.
#[derive(Clone, Copy, Debug)]
pub struct Block {
    pub start: usize,
    pub len: usize,
    pub step: usize,
    pub average: bool,
}

impl Orders {
    pub fn plain(p: usize, q: usize) -> Orders {
        Orders { p, sp: 0, q, sq: 0, period: 1 }
    }

    /// The number of coefficients, in the order φ, Φ, θ, Θ.
    pub fn count(&self) -> usize {
        self.p + self.sp + self.q + self.sq
    }

    pub fn blocks(&self) -> [Block; 4] {
        let block = |start, len, step, average| Block { start, len, step, average };
        [
            block(0, self.p, 1, false),
            block(self.p, self.sp, self.period, false),
            block(self.p + self.sp, self.q, 1, true),
            block(self.p + self.sp + self.q, self.sq, self.period, true),
        ]
    }

    /// Whether each coefficient belongs to a moving average.
    fn averages(&self) -> Vec<bool> {
        self.blocks().iter().flat_map(|b| vec![b.average; b.len]).collect()
    }

    pub fn ar_lag(&self) -> usize {
        self.p + self.period * self.sp
    }

    pub fn ma_lag(&self) -> usize {
        self.q + self.period * self.sq
    }

    /// The size of the filter's state.
    pub fn state(&self) -> usize {
        self.ar_lag().max(self.ma_lag())
    }
}

/// What the parameters given are: partial autocorrelations or the coefficients themselves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Space {
    Partials,
    Coefficients,
}

/// How numbers with derivatives in k variables are laid out: the value, then (order 1) the k first
/// derivatives, then (order 2) the second derivatives of each pair a ≤ b.
struct Jets {
    k: usize,
    pairs: Vec<(usize, usize)>,
    len: usize,
}

impl Jets {
    fn new(k: usize, order: usize) -> Jets {
        let k = if order == 0 { 0 } else { k };
        let pairs: Vec<(usize, usize)> = if order < 2 { Vec::new() } else { (0..k).flat_map(|a| (a..k).map(move |b| (a, b))).collect() };
        let len = 1 + k + pairs.len();
        Jets { k, pairs, len }
    }

    fn zero<T: Real>(&self) -> Vec<T> {
        vec![T::default(); self.len]
    }

    fn constant<T: Real>(&self, x: T) -> Vec<T> {
        let mut out = self.zero();
        out[0] = x;
        out
    }

    fn variable<T: Real>(&self, x: T, i: usize) -> Vec<T> {
        let mut out = self.constant(x);
        if i < self.k {
            out[1 + i] = T::of(1.0);
        }
        out
    }

    /// out += a·b.
    fn add_product<T: Real>(&self, out: &mut [T], a: &[T], b: &[T]) {
        out[0] = out[0] + a[0] * b[0];
        for i in 1..=self.k {
            out[i] = out[i] + a[0] * b[i] + a[i] * b[0];
        }
        for (n, &(i, j)) in self.pairs.iter().enumerate() {
            let at = 1 + self.k + n;
            out[at] = out[at] + a[0] * b[at] + a[1 + i] * b[1 + j] + a[1 + j] * b[1 + i] + a[at] * b[0];
        }
    }

    fn product<T: Real>(&self, a: &[T], b: &[T]) -> Vec<T> {
        let mut out = self.zero();
        self.add_product(&mut out, a, b);
        out
    }

    /// out = a·b, in the filter's own loop, which allocates nothing.
    fn set_product<T: Real>(&self, out: &mut [T], a: &[T], b: &[T]) {
        out.iter_mut().for_each(|x| *x = T::default());
        self.add_product(out, a, b);
    }

    /// 1/a.
    fn reciprocal<T: Real>(&self, a: &[T], out: &mut [T]) {
        let r = T::of(1.0) / a[0];
        let r2 = r * r;
        let r3 = r2 * r;
        out[0] = r;
        for i in 1..=self.k {
            out[i] = -(a[i] * r2);
        }
        for (n, &(i, j)) in self.pairs.iter().enumerate() {
            let at = 1 + self.k + n;
            let square = a[1 + i] * a[1 + j] * r3;
            out[at] = square + square - a[at] * r2;
        }
    }

    /// ln a, given 1/a's value at its first place.
    fn add_ln<T: Real>(&self, out: &mut [T], a: &[T]) {
        let r = T::of(1.0) / a[0];
        out[0] = out[0] + a[0].ln();
        for i in 1..=self.k {
            out[i] = out[i] + a[i] * r;
        }
        for (n, &(i, j)) in self.pairs.iter().enumerate() {
            let at = 1 + self.k + n;
            out[at] = out[at] + a[at] * r - (a[1 + i] * r) * (a[1 + j] * r);
        }
    }

    /// out += x·c for a vector x of jets (each component a run of m numbers) and a jet c.
    fn add_scaled<T: Real>(&self, out: &mut [T], x: &[T], c: &[T], m: usize) {
        axpy(&mut out[..m], &x[..m], c[0]);
        for i in 1..=self.k {
            let own = &mut out[i * m..(i + 1) * m];
            axpy2(own, &x[..m], c[i], &x[i * m..(i + 1) * m], c[0]);
        }
        for (n, &(i, j)) in self.pairs.iter().enumerate() {
            let at = 1 + self.k + n;
            let own = &mut out[at * m..(at + 1) * m];
            axpy2(own, &x[..m], c[at], &x[at * m..(at + 1) * m], c[0]);
            axpy2(own, &x[(1 + i) * m..(2 + i) * m], c[1 + j], &x[(1 + j) * m..(2 + j) * m], c[1 + i]);
        }
    }
}

fn axpy<T: Real>(out: &mut [T], x: &[T], c: T) {
    for (o, x) in out.iter_mut().zip(x) {
        *o = *o + *x * c;
    }
}

fn axpy2<T: Real>(out: &mut [T], x: &[T], c: T, y: &[T], d: T) {
    for ((o, x), y) in out.iter_mut().zip(x).zip(y) {
        *o = *o + *x * c + *y * d;
    }
}

/// A polynomial 1 − Σ cₗBˡ as its nonzero terms, each a lag with its jet.
type Terms<T> = Vec<(usize, Vec<T>)>;

/// The model's polynomials with derivatives in the parameters.
struct Polynomials<T> {
    /// Each coefficient, in the order φ, Φ, θ, Θ.
    coefficients: Vec<Vec<T>>,
    /// φ(B)Φ(Bˢ) and θ(B)Θ(Bˢ).
    ar: Terms<T>,
    ma: Terms<T>,
}

/// A block's coefficients from its partial autocorrelations, by Durbin and Levinson's step up:
/// cₖ,ₖ = rₖ and cₖ,ᵢ = cₖ₋₁,ᵢ − rₖ·cₖ₋₁,ₖ₋ᵢ.
fn step_up<T: Real>(jets: &Jets, partials: &[Vec<T>]) -> Vec<Vec<T>> {
    let mut c: Vec<Vec<T>> = Vec::with_capacity(partials.len());
    for (k, r) in partials.iter().enumerate() {
        let minus: Vec<T> = r.iter().map(|x| -*x).collect();
        let next: Vec<Vec<T>> = (0..k)
            .map(|i| {
                let mut out = c[i].clone();
                jets.add_product(&mut out, &minus, &c[k - 1 - i]);
                out
            })
            .chain([r.clone()])
            .collect();
        c = next;
    }
    c
}

/// (1 − Σ aᵢBⁱ)(1 − Σ bⱼB^{sj}) as its own 1 − Σ cₗBˡ.
fn multiply<T: Real>(jets: &Jets, a: &[Vec<T>], b: &[Vec<T>], step: usize) -> Terms<T> {
    let mut dense: Vec<Option<Vec<T>>> = vec![None; a.len() + step * b.len() + 1];
    let mut put = |lag: usize, c: Vec<T>| match &mut dense[lag] {
        Some(own) => own.iter_mut().zip(&c).for_each(|(o, x)| *o = *o + *x),
        empty => *empty = Some(c),
    };
    for (i, x) in a.iter().enumerate() {
        put(i + 1, x.clone());
    }
    for (j, y) in b.iter().enumerate() {
        put(step * (j + 1), y.clone());
        for (i, x) in a.iter().enumerate() {
            put(step * (j + 1) + i + 1, jets.product(x, y).iter().map(|v| -*v).collect());
        }
    }
    dense.into_iter().enumerate().filter_map(|(lag, c)| c.map(|c| (lag, c))).collect()
}

fn polynomials<T: Real>(jets: &Jets, orders: &Orders, parameters: &[f64], space: Space) -> Polynomials<T> {
    let mut coefficients: Vec<Vec<T>> = Vec::with_capacity(parameters.len());
    for block in orders.blocks() {
        let own: Vec<Vec<T>> = (block.start..block.start + block.len).map(|i| jets.variable(T::of(parameters[i]), i)).collect();
        coefficients.extend(if space == Space::Partials { step_up(jets, &own) } else { own });
    }
    let part = |b: Block| &coefficients[b.start..b.start + b.len];
    let [ar, sar, ma, sma] = orders.blocks();
    let (ar, ma) = (multiply(jets, part(ar), part(sar), orders.period), multiply(jets, part(ma), part(sma), orders.period));
    Polynomials { coefficients, ar, ma }
}

/// The start of the filter: V₁ = γ₀/σ² and the vector k₁ of the covariances of the first state with
/// z₁, component by component; None where the autoregressive part is not stationary.
fn stationary_start<T: Real>(jets: &Jets, orders: &Orders, poly: &Polynomials<T>) -> Option<(Vec<T>, Vec<T>)> {
    let (ar_lag, ma_lag, m) = (orders.ar_lag(), orders.ma_lag(), orders.state());
    let len = jets.len;
    let one = T::of(1.0);

    // The autoregression u of φ*(B)uₜ = aₜ: step its coefficients down to its partials, then its
    // variance 1/Π(1 − r²) and its autocovariances order by order.
    let mut levels: Vec<Vec<T>> = vec![Vec::new(); ar_lag + 1];
    let mut top = vec![T::default(); ar_lag * len];
    for (lag, c) in &poly.ar {
        top[(lag - 1) * len..lag * len].copy_from_slice(c);
    }
    levels[ar_lag] = top;
    let mut variance = jets.constant(one);
    let mut inverse = jets.zero::<T>();
    for k in (1..=ar_lag).rev() {
        let r: Vec<T> = levels[k][(k - 1) * len..k * len].to_vec();
        let mut rest = jets.constant(one);
        let minus: Vec<T> = r.iter().map(|x| -*x).collect();
        jets.add_product(&mut rest, &minus, &r);
        if rest[0].get() <= 0.0 || !rest[0].get().is_finite() {
            return None;
        }
        jets.reciprocal(&rest, &mut inverse);
        variance = jets.product(&variance, &inverse);
        let mut below = vec![T::default(); (k - 1) * len];
        for i in 1..k {
            let mut sum = levels[k][(i - 1) * len..i * len].to_vec();
            jets.add_product(&mut sum, &r, &levels[k][(k - i - 1) * len..(k - i) * len]);
            jets.add_product(&mut below[(i - 1) * len..i * len], &sum, &inverse);
        }
        levels[k - 1] = below;
    }
    let most = ar_lag.max(1) - 1 + ma_lag;
    let mut gamma_u: Vec<Vec<T>> = Vec::with_capacity(most + 1);
    gamma_u.push(variance);
    for k in 1..=most {
        let mut g = jets.zero();
        if k <= ar_lag {
            for i in 1..=k {
                jets.add_product(&mut g, &levels[k][(i - 1) * len..i * len], &gamma_u[k - i]);
            }
        } else {
            for (lag, c) in &poly.ar {
                jets.add_product(&mut g, c, &gamma_u[k - lag]);
            }
        }
        gamma_u.push(g);
    }

    // z = θ*(B)u, so γ(h) = Σⱼ cⱼ·γᵤ(h − j) with cⱼ the products of θ*'s own coefficients.
    let mut full: Terms<T> = vec![(0, jets.constant(one))];
    full.extend(poly.ma.iter().map(|(lag, c)| (*lag, c.iter().map(|x| -*x).collect())));
    let mut c: Vec<Option<Vec<T>>> = vec![None; ma_lag + 1];
    for (n, (i, a)) in full.iter().enumerate() {
        for (j, b) in &full[n..] {
            jets.add_product(c[j - i].get_or_insert_with(|| jets.zero()), a, b);
        }
    }
    let gamma: Vec<Vec<T>> = (0..ar_lag.max(1))
        .map(|h| {
            let mut g = jets.zero();
            for (j, c) in c.iter().enumerate() {
                if let Some(c) = c {
                    jets.add_product(&mut g, c, &gamma_u[h.abs_diff(j)]);
                    if j > 0 {
                        jets.add_product(&mut g, c, &gamma_u[h + j]);
                    }
                }
            }
            g
        })
        .collect();

    // ψ₀ = 1, ψⱼ = Σ φ*ᵢψⱼ₋ᵢ − θ*ⱼ, up to the moving average's longest lag.
    let mut psi: Vec<Vec<T>> = Vec::with_capacity(ma_lag + 1);
    psi.push(jets.constant(one));
    for j in 1..=ma_lag {
        let mut w = jets.zero();
        for (lag, c) in poly.ar.iter().filter(|(lag, _)| *lag <= j) {
            jets.add_product(&mut w, c, &psi[j - lag]);
        }
        if let Some((_, c)) = poly.ma.iter().find(|(lag, _)| *lag == j) {
            w.iter_mut().zip(c).for_each(|(w, c)| *w = *w - *c);
        }
        psi.push(w);
    }

    // k₁'s place i: Σ_{l ≥ i} φ*ₗγ(l − i) − Σ_{l ≥ i} θ*ₗψₗ₋ᵢ.
    let mut gain = vec![T::default(); len * m];
    let mut own = jets.zero::<T>();
    for i in 1..=m {
        own.iter_mut().for_each(|x| *x = T::default());
        for (lag, c) in poly.ma.iter().filter(|(lag, _)| *lag >= i) {
            jets.add_product(&mut own, c, &psi[lag - i]);
        }
        own.iter_mut().for_each(|x| *x = -*x);
        for (lag, c) in poly.ar.iter().filter(|(lag, _)| *lag >= i) {
            jets.add_product(&mut own, c, &gamma[lag - i]);
        }
        for (n, x) in own.iter().enumerate() {
            gain[n * m + i - 1] = *x;
        }
    }
    let variance = gamma.into_iter().next()?;
    Some((variance, gain))
}

/// One or two series' state: what the past says of the next m values, component by component.
struct Track<T> {
    state: Vec<T>,
    next: Vec<T>,
    error: Vec<T>,
    scaled: Vec<T>,
    first: Vec<T>,
    own: Vec<T>,
    /// In the settled recursion, where the state's first place stands.
    at: usize,
}

impl<T: Real> Track<T> {
    fn new(jets: &Jets, m: usize) -> Track<T> {
        Track {
            state: vec![T::default(); jets.len * m],
            next: vec![T::default(); jets.len * m],
            error: jets.zero(),
            scaled: jets.zero(),
            first: jets.zero(),
            own: jets.zero(),
            at: 0,
        }
    }

    /// The prediction error of the value z.
    fn predict(&mut self, z: T, m: usize) {
        for (n, e) in self.error.iter_mut().enumerate() {
            *e = if m > 0 { -self.state[n * m + self.at] } else { T::default() };
        }
        self.error[0] = self.error[0] + z;
    }

    /// The state's step while the gain still changes: shift(s) + φ*·s[0] + k·(e/V).
    fn step(&mut self, jets: &Jets, ar: &Terms<T>, gain: &[T], rv: &[T], m: usize) {
        jets.set_product(&mut self.scaled, &self.error, rv);
        for n in 0..jets.len {
            let (from, to) = (&self.state[n * m..(n + 1) * m], &mut self.next[n * m..(n + 1) * m]);
            to[..m - 1].copy_from_slice(&from[1..]);
            to[m - 1] = T::default();
        }
        for (n, x) in self.first.iter_mut().enumerate() {
            *x = self.state[n * m];
        }
        add_terms(jets, &mut self.next, ar, &self.first, &mut self.own, m);
        jets.add_scaled(&mut self.next, gain, &self.scaled, m);
        std::mem::swap(&mut self.state, &mut self.next);
    }

    /// The step once the gain has settled: shift(s) + φ*·z − θ*·e, at the polynomials' own lags.
    fn settled_step(&mut self, jets: &Jets, poly: &Polynomials<T>, z: T, m: usize) {
        for n in 0..jets.len {
            self.state[n * m + self.at] = T::default();
        }
        self.at = if self.at + 1 == m { 0 } else { self.at + 1 };
        let place = |lag: usize, at: usize| (at + lag - 1) % m;
        for (lag, c) in &poly.ar {
            let i = place(*lag, self.at);
            for (n, c) in c.iter().enumerate() {
                self.state[n * m + i] = self.state[n * m + i] + *c * z;
            }
        }
        for (lag, c) in &poly.ma {
            let i = place(*lag, self.at);
            jets.set_product(&mut self.scaled, c, &self.error);
            for (n, x) in self.scaled.iter().enumerate() {
                self.state[n * m + i] = self.state[n * m + i] - *x;
            }
        }
    }
}

/// out[lag − 1] += cₗₐ_g·h for each term of a polynomial.
fn add_terms<T: Real>(jets: &Jets, out: &mut [T], terms: &Terms<T>, h: &[T], own: &mut [T], m: usize) {
    for (lag, c) in terms {
        jets.set_product(own, c, h);
        for (n, x) in own.iter().enumerate() {
            out[n * m + lag - 1] = out[n * m + lag - 1] + *x;
        }
    }
}

/// What the filter leaves behind, when asked: each value's prediction error, the ones' and the
/// error's variance over σ², and the filter as it stands after the last value.
#[derive(Default)]
struct Left<T> {
    steps: Vec<(T, T, T)>,
    state: Vec<T>,
    ones: Vec<T>,
    variance: T,
    gain: Vec<T>,
    last: Vec<T>,
}

/// The sums the likelihood is made of, with their derivatives.
struct Sums<T> {
    /// Σe²/V of the series, of the series with the ones, and of the ones; Σ ln V.
    zz: Vec<T>,
    zu: Vec<T>,
    uu: Vec<T>,
    log_det: Vec<T>,
    /// How many values came before the gain settled, which take about five times the work.
    unsettled: usize,
}

fn filter<T: Real>(
    jets: &Jets,
    orders: &Orders,
    poly: &Polynomials<T>,
    z: &[T],
    constant: bool,
    mut left: Option<&mut Left<T>>,
) -> Option<Sums<T>> {
    let m = orders.state();
    let len = jets.len;
    let (mut variance, mut gain) = stationary_start(jets, orders, poly)?;
    let mut last = gain.clone();
    let mut sums = Sums { zz: jets.zero(), zu: jets.zero(), uu: jets.zero(), log_det: jets.zero(), unsettled: 0 };
    let mut series = Track::new(jets, m);
    let mut ones = constant.then(|| Track::new(jets, m));
    let mut rv = jets.zero::<T>();
    let mut shifted = vec![T::default(); len * m];
    let mut next_gain = vec![T::default(); len * m];
    let (mut scaled, mut h, mut ratio, mut own) = (jets.zero::<T>(), jets.zero::<T>(), jets.zero::<T>(), jets.zero::<T>());
    let mut settled = m == 0;
    let one = T::of(1.0);
    for z in z {
        if settled {
            rv.iter_mut().for_each(|x| *x = T::default());
            rv[0] = one;
        } else {
            if variance[0].get() <= 0.0 || !variance[0].get().is_finite() {
                return None;
            }
            sums.unsettled += 1;
            jets.reciprocal(&variance, &mut rv);
            jets.add_ln(&mut sums.log_det, &variance);
        }
        series.predict(*z, m);
        if let Some(ones) = &mut ones {
            ones.predict(one, m);
        }
        if let Some(left) = left.as_mut() {
            left.steps.push((series.error[0], ones.as_ref().map_or(T::default(), |o| o.error[0]), if settled { one } else { variance[0] }));
        }
        for (track, other, out) in [
            (Some(&series), Some(&series), &mut sums.zz),
            (ones.as_ref(), Some(&series), &mut sums.zu),
            (ones.as_ref(), ones.as_ref(), &mut sums.uu),
        ] {
            if let (Some(track), Some(other)) = (track, other) {
                if settled {
                    jets.add_product(out, &track.error, &other.error);
                } else {
                    jets.set_product(&mut scaled, &track.error, &rv);
                    jets.add_product(out, &scaled, &other.error);
                }
            }
        }
        if m == 0 {
            continue;
        }
        if settled {
            series.settled_step(jets, poly, *z, m);
            if let Some(ones) = &mut ones {
                ones.settled_step(jets, poly, one, m);
            }
            continue;
        }
        series.step(jets, &poly.ar, &gain, &rv, m);
        if let Some(ones) = &mut ones {
            ones.step(jets, &poly.ar, &gain, &rv, m);
        }
        // The gain's own step.
        for (n, x) in h.iter_mut().enumerate() {
            *x = last[n * m];
        }
        jets.set_product(&mut ratio, &h, &rv);
        ratio.iter_mut().for_each(|x| *x = -*x);
        for n in 0..len {
            let (from, to) = (&last[n * m..(n + 1) * m], &mut shifted[n * m..(n + 1) * m]);
            to[..m - 1].copy_from_slice(&from[1..]);
            to[m - 1] = T::default();
        }
        add_terms(jets, &mut shifted, &poly.ar, &h, &mut own, m);
        next_gain.copy_from_slice(&gain);
        jets.add_scaled(&mut next_gain, &shifted, &ratio, m);
        jets.add_scaled(&mut shifted, &gain, &ratio, m);
        std::mem::swap(&mut gain, &mut next_gain);
        std::mem::swap(&mut last, &mut shifted);
        jets.add_product(&mut variance, &h, &ratio);
        let most = last.iter().fold(0.0f64, |a, x| a.max(x.get().abs()));
        if most * most < T::SETTLED {
            settled = true;
        }
    }
    if let Some(left) = left {
        fn turned<T: Real>(track: &Track<T>, m: usize) -> Vec<T> {
            [&track.state[track.at..m], &track.state[..track.at]].concat()
        }
        left.state = turned(&series, m);
        left.ones = ones.as_ref().map(|ones| turned(ones, m)).unwrap_or_default();
        if settled {
            // The settled gain: φ* − θ*.
            gain[..m].iter_mut().for_each(|x| *x = T::default());
            last[..m].iter_mut().for_each(|x| *x = T::default());
            for (lag, c) in &poly.ar {
                gain[lag - 1] = gain[lag - 1] + c[0];
            }
            for (lag, c) in &poly.ma {
                gain[lag - 1] = gain[lag - 1] - c[0];
            }
            variance[0] = one;
        }
        (left.variance, left.gain, left.last) = (variance[0], gain[..m].to_vec(), last[..m].to_vec());
    }
    Some(sums)
}

/// What is made as small as can be: −2 ln L with μ and σ² at their best (up to a constant), or the
/// logarithm of the sum of squares S alone times n (unconditional least squares).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Criterion {
    Likelihood,
    LeastSquares,
}

/// The criterion at a point, with its derivatives in the parameters, and what it is made of.
#[derive(Clone, Debug)]
pub struct Value {
    /// n ln S + Σ ln V, or n ln S.
    pub f: f64,
    pub gradient: Vec<Dd>,
    pub hessian: Vec<Vec<Dd>>,
    /// S at μ̂.
    pub ss: Dd,
    pub log_det: f64,
    /// μ̂, 0 without a constant, and its derivatives; Σe²/V of the ones.
    pub mean: Dd,
    pub mean_gradient: Vec<Dd>,
    pub information: Dd,
    /// The coefficients φ, Φ, θ, Θ and their derivatives in the parameters, row by row.
    pub coefficients: Vec<Dd>,
    pub jacobian: Vec<Vec<Dd>>,
    /// The work it took, in values filtered with a settled gain.
    pub work: u64,
}

/// A series ready for the likelihood, in units where it is near 1 and about its own mean.
#[derive(Clone, Debug)]
pub struct Series {
    pub values: Vec<Dd>,
    plain: Vec<f64>,
    pub constant: bool,
}

impl Series {
    pub fn new(values: Vec<Dd>, constant: bool) -> Series {
        let plain = values.iter().map(|v| v.to_f64()).collect();
        Series { values, plain, constant }
    }
    pub fn len(&self) -> usize {
        self.values.len()
    }
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }
}

/// Numbers a series can be read as.
trait Values: Real {
    fn of_series(series: &Series) -> &[Self];
}
impl Values for f64 {
    fn of_series(series: &Series) -> &[f64] {
        &series.plain
    }
}
impl Values for Dd {
    fn of_series(series: &Series) -> &[Dd] {
        &series.values
    }
}

fn evaluate_in<T: Values>(
    orders: &Orders,
    series: &Series,
    parameters: &[f64],
    space: Space,
    criterion: Criterion,
    order: usize,
) -> Option<Value> {
    let jets = Jets::new(orders.count(), order);
    let poly = polynomials::<T>(&jets, orders, parameters, space);
    let sums = filter(&jets, orders, &poly, T::of_series(series), series.constant, None)?;
    // S = zz − zu²/uu and μ̂ = zu/uu.
    let mut mean = jets.zero::<T>();
    let mut ss = sums.zz.clone();
    if series.constant {
        let mut inverse = jets.zero();
        jets.reciprocal(&sums.uu, &mut inverse);
        mean = jets.product(&sums.zu, &inverse);
        let minus: Vec<T> = mean.iter().map(|x| -*x).collect();
        jets.add_product(&mut ss, &minus, &sums.zu);
    }
    if !(ss[0].get() > 0.0 && ss[0].get().is_finite()) {
        return None;
    }
    let mut log_ss = jets.zero();
    jets.add_ln(&mut log_ss, &ss);
    let n = T::of(series.len() as f64);
    let f: Vec<Dd> = log_ss
        .iter()
        .zip(&sums.log_det)
        .map(|(s, d)| (*s * n + if criterion == Criterion::Likelihood { *d } else { T::default() }).exact())
        .collect();
    if f.iter().any(|x| !x.hi.is_finite()) {
        return None;
    }
    let k = jets.k;
    let mut hessian = vec![vec![Dd::ZERO; k]; if order == 2 { k } else { 0 }];
    for (at, &(i, j)) in jets.pairs.iter().enumerate() {
        hessian[i][j] = f[1 + k + at];
        hessian[j][i] = f[1 + k + at];
    }
    let first = |x: &[T]| x[1..=k].iter().map(|x| x.exact()).collect::<Vec<Dd>>();
    Some(Value {
        f: f[0].to_f64(),
        gradient: f[1..=k].to_vec(),
        hessian,
        ss: ss[0].exact(),
        log_det: sums.log_det[0].get(),
        mean: mean[0].exact(),
        mean_gradient: first(&mean),
        information: sums.uu[0].exact(),
        coefficients: poly.coefficients.iter().map(|c| c[0].exact()).collect(),
        jacobian: poly.coefficients.iter().map(|c| first(c)).collect(),
        work: (series.len() + 4 * sums.unsettled) as u64,
    })
}

/// The criterion at the parameters given, with derivatives up to `order` (0, 1 or 2), in doubles;
/// None outside the stationary region or where the series is fitted exactly.
pub fn evaluate(orders: &Orders, series: &Series, parameters: &[f64], space: Space, criterion: Criterion, order: usize) -> Option<Value> {
    evaluate_in::<f64>(orders, series, parameters, space, criterion, order)
}

/// `evaluate` in double-double arithmetic, each result rounded once at the end.
pub fn evaluate_exactly(
    orders: &Orders,
    series: &Series,
    parameters: &[f64],
    space: Space,
    criterion: Criterion,
    order: usize,
) -> Option<Value> {
    evaluate_in::<Dd>(orders, series, parameters, space, criterion, order)
}

// ----- the search -----

/// The eigenvalues and eigenvectors (by rows) of a small symmetric matrix, by Jacobi's rotations.
fn eigen(a: &[Vec<f64>]) -> (Vec<f64>, Vec<Vec<f64>>) {
    let n = a.len();
    let mut a = a.to_vec();
    let mut v: Vec<Vec<f64>> = (0..n).map(|i| (0..n).map(|j| f64::from(u8::from(i == j))).collect()).collect();
    for _ in 0..60 {
        let off: f64 = (0..n).flat_map(|i| (0..i).map(move |j| (i, j))).map(|(i, j)| a[i][j] * a[i][j]).sum();
        let on: f64 = (0..n).map(|i| a[i][i] * a[i][i]).sum();
        if off <= 1e-34 * on || off == 0.0 {
            break;
        }
        for p in 0..n {
            for q in p + 1..n {
                if a[p][q] == 0.0 {
                    continue;
                }
                let theta = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
                let t = if theta.abs() > 1e150 { 0.5 / theta } else { theta.signum() / (theta.abs() + (theta * theta + 1.0).sqrt()) };
                let t = if theta == 0.0 { 1.0 } else { t };
                let c = 1.0 / (t * t + 1.0).sqrt();
                let s = t * c;
                for row in a.iter_mut() {
                    let (x, y) = (row[p], row[q]);
                    row[p] = c * x - s * y;
                    row[q] = s * x + c * y;
                }
                let (upper, lower) = a.split_at_mut(q);
                for (x, y) in upper[p].iter_mut().zip(lower[0].iter_mut()) {
                    (*x, *y) = (c * *x - s * *y, s * *x + c * *y);
                }
                let (upper, lower) = v.split_at_mut(q);
                for (x, y) in upper[p].iter_mut().zip(lower[0].iter_mut()) {
                    (*x, *y) = (c * *x - s * *y, s * *x + c * *y);
                }
            }
        }
    }
    ((0..n).map(|i| a[i][i]).collect(), v)
}

/// A place where the search came to rest.
#[derive(Clone, Debug)]
pub struct Point {
    /// The partial autocorrelations of each polynomial.
    pub partials: Vec<f64>,
    pub f: f64,
}

/// How close to ±1 an autoregressive partial, or any partial of a least-squares fit, may come
/// before the search is taken to run off.
const EDGE: f64 = 1.0 - 1e-9;

/// How a search from one start ended.
enum End {
    /// At rest where the criterion is least about it.
    Settled(Point),
    /// Still falling toward the edge of the stationary region, at this height when it was left.
    Ran(f64),
    /// Nowhere: it started outside, came to rest at a point that is not a least, or was about to reach
    /// a point already known.
    Nowhere,
}

/// The search from one start: Newton's method with each eigenvalue of the Hessian taken by its
/// size, within the box, each step halved until the criterion falls.
fn descend(orders: &Orders, series: &Series, criterion: Criterion, start: &[f64], known: &[Point], work: &mut u64) -> End {
    let k = orders.count();
    let averages = orders.averages();
    // Whether a coordinate may reach ±1.
    let closed: Vec<bool> = averages.iter().map(|&a| a && criterion == Criterion::Likelihood).collect();
    let value = |x: &[f64], order: usize| evaluate(orders, series, x, Space::Partials, criterion, order);
    let mut x = start.to_vec();
    let Some(mut v) = value(&x, 2) else { return End::Nowhere };
    let mut kicks = 0;
    let mut before = v.f;
    for iteration in 0..200 {
        *work += v.work;
        // Toward the edge the criterion can go on falling by less and less along a valley where an
        // autoregressive root and a moving average one both near the unit circle and cancel.
        if iteration % 10 == 9 {
            let edge = (0..k).any(|i| !closed[i] && x[i].abs() > 0.9999);
            if edge && before - v.f < 0.01 {
                return End::Ran(v.f);
            }
            before = v.f;
        }
        let g: Vec<f64> = v.gradient.iter().map(|g| g.to_f64()).collect();
        let h: Vec<Vec<f64>> = v.hessian.iter().map(|row| row.iter().map(|h| h.to_f64()).collect()).collect();
        // The step over the coordinates free to move: one at ±1 whose step points out is held.
        let mut free: Vec<usize> = (0..k).collect();
        let (mut step, mut lowest, mut away);
        loop {
            let own: Vec<Vec<f64>> = free.iter().map(|&i| free.iter().map(|&j| h[i][j]).collect()).collect();
            let (values, vectors) = eigen(&own);
            let top = values.iter().fold(0.0f64, |a, l| a.max(l.abs()));
            step = vec![0.0; k];
            lowest = f64::INFINITY;
            away = vec![0.0; k];
            for (l, vector) in values.iter().zip(&vectors) {
                let along: f64 = vector.iter().zip(&free).map(|(c, &i)| c * g[i]).sum();
                if l.abs() > 1e-13 * top {
                    for (c, &i) in vector.iter().zip(&free) {
                        step[i] -= c * along / l.abs();
                    }
                }
                if *l < lowest {
                    lowest = *l;
                    away = vec![0.0; k];
                    for (c, &i) in vector.iter().zip(&free) {
                        away[i] = *c;
                    }
                }
            }
            if top > 0.0 {
                lowest /= top;
            }
            let held = free.iter().position(|&i| closed[i] && x[i].abs() == 1.0 && step[i] * x[i] >= 0.0);
            match held {
                Some(at) => {
                    free.remove(at);
                }
                None => break,
            }
        }
        let gain: f64 = -step.iter().zip(&g).map(|(s, g)| s * g).sum::<f64>();
        if gain < 1e-13 {
            // Settled. A least has no direction down: neither along the lowest eigenvector nor
            // inward from a coordinate held at ±1.
            let saddle = !free.is_empty() && lowest < -1e-9;
            let mut tries: Vec<Vec<f64>> = Vec::new();
            if saddle {
                for size in [0.03, 0.1, 0.3] {
                    for sign in [1.0, -1.0] {
                        tries.push(x.iter().zip(&away).map(|(x, a)| x + sign * size * a).collect());
                    }
                }
            }
            for i in (0..k).filter(|i| !free.contains(i)) {
                for size in [0.01, 0.03, 0.1, 0.3] {
                    let mut y = x.clone();
                    y[i] -= size * x[i];
                    tries.push(y);
                }
            }
            let inside = |y: &Vec<f64>| !y.iter().zip(&closed).any(|(y, &c)| y.abs() > 1.0 || (!c && y.abs() >= EDGE));
            let lower = |y: &Vec<f64>| inside(y) && value(y, 0).is_some_and(|w| w.f < v.f - 1e-9);
            let found = if kicks < 20 { tries.into_iter().find(lower) } else { None };
            match found.and_then(|y| value(&y, 2).map(|w| (y, w))) {
                Some((y, w)) => {
                    kicks += 1;
                    (x, v) = (y, w);
                    continue;
                }
                None if saddle => return End::Nowhere,
                None => return End::Settled(Point { partials: x, f: v.f }),
            }
        }
        let longest = step.iter().fold(0.0f64, |a, s| a.max(s.abs()));
        // A short step onto a point already known, down to its very height, needs no more of them.
        let reaches = |p: &Point| {
            (0.5 * gain - (v.f - p.f)).abs() < 0.1 * gain
                && x.iter().zip(&step).zip(&p.partials).all(|((x, s), p)| (x + s - p).abs() < 0.1 * longest)
        };
        if lowest > 0.0 && longest < 0.02 && known.iter().any(reaches) {
            return End::Nowhere;
        }
        // No coordinate moves more than half the box at once.
        let mut size = if longest > 0.5 { 0.5 / longest } else { 1.0 };
        let mut moved = None;
        for _ in 0..60 {
            let y: Vec<f64> = (0..k)
                .map(|i| {
                    let y = x[i] + size * step[i];
                    if closed[i] {
                        y.clamp(-1.0, 1.0)
                    } else {
                        // At most nine tenths of the way to the edge.
                        let most = x[i].abs() + 0.9 * (1.0 - x[i].abs());
                        y.clamp(-most, most)
                    }
                })
                .collect();
            if y == x {
                break;
            }
            if let Some(w) = value(&y, 0)
                && (w.f < v.f - 1e-4 * size * gain || (gain < 1e-7 && w.f <= v.f + 1e-12 * v.f.abs().max(1.0)))
            {
                moved = Some(y);
                break;
            }
            size *= 0.5;
        }
        let Some(y) = moved else {
            // No step lowers it any further: settled as far as doubles can tell.
            return if gain < 1e-6 && lowest > -1e-9 { End::Settled(Point { partials: x, f: v.f }) } else { End::Nowhere };
        };
        if y.iter().zip(&closed).any(|(y, &c)| !c && y.abs() >= EDGE) {
            return End::Ran(v.f);
        }
        x = y;
        match value(&x, 2) {
            Some(w) => v = w,
            None => return End::Nowhere,
        }
    }
    if (0..k).any(|i| !closed[i] && x[i].abs() > 0.9999) { End::Ran(v.f) } else { End::Nowhere }
}

/// The i-th number of the van der Corput sequence in a base, for Halton's points.
fn van_der_corput(mut i: usize, base: usize) -> f64 {
    let (mut out, mut share) = (0.0, 1.0);
    while i > 0 {
        share /= base as f64;
        out += share * (i % base) as f64;
        i /= base;
    }
    out
}

/// The partial autocorrelations of a polynomial from its coefficients, by Durbin and Levinson's
/// step down; None outside the stationary region.
pub fn step_down(coefficients: &[f64]) -> Option<Vec<f64>> {
    let mut c = coefficients.to_vec();
    let mut out = vec![0.0; c.len()];
    for k in (0..c.len()).rev() {
        let r = c[k];
        if r.is_nan() || r.abs() >= 1.0 {
            return None;
        }
        out[k] = r;
        let rest = (1.0 - r) * (1.0 + r);
        c = (0..k).map(|i| (c[i] + r * c[k - 1 - i]) / rest).collect();
    }
    Some(out)
}

/// The coefficients of a polynomial from its partial autocorrelations.
pub fn step_up_plain(partials: &[f64]) -> Vec<f64> {
    let mut c: Vec<f64> = Vec::with_capacity(partials.len());
    for (k, &r) in partials.iter().enumerate() {
        c = (0..k).map(|i| c[i] - r * c[k - 1 - i]).chain([r]).collect();
    }
    c
}

/// The partials of (1 − Σ cᵢBⁱ)·(1 − f₁B − f₂B² …), its roots drawn a hair inside the unit circle.
fn times(partials: &[f64], factor: &[f64]) -> Option<Vec<f64>> {
    let own: Vec<f64> = partials.iter().map(|r| r.clamp(-0.98, 0.98)).collect();
    let c = step_up_plain(&own);
    let mut full = vec![0.0; c.len() + factor.len()];
    for (i, a) in [1.0].into_iter().chain(c.iter().map(|c| -c)).enumerate() {
        for (j, b) in [1.0].into_iter().chain(factor.iter().map(|f| -f)).enumerate() {
            if i + j > 0 {
                full[i + j - 1] -= a * b;
            }
        }
    }
    step_down(&full)
}

/// The bases of Halton's points, one for each coordinate.
const PRIMES: [usize; 24] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83, 89];

/// Where the search may start: the middle of the box, a little to one side of it, and points spread
/// over it (a grid for one parameter, Halton's points for more), closer together near ±1; and points
/// where a factor of the autoregressive part and one of the moving average part nearly cancel, the
/// likelihood's narrow second peaks, about each base given (smaller models' fits).
fn pool(orders: &Orders, criterion: Criterion, most: usize, bases: &dyn Fn(&Orders) -> Vec<Vec<f64>>) -> Vec<Vec<f64>> {
    let k = orders.count();
    let mut out: Vec<Vec<f64>> = vec![vec![0.0; k], vec![0.1; k]];
    let spread = |u: f64| 0.98 * (std::f64::consts::PI * (u - 0.5)).sin();
    if k == 1 {
        out.extend((0..=32).map(|i| vec![spread(f64::from(i) / 32.0)]));
    } else {
        for i in 1..=(40 * k).min(most) {
            out.push((0..k).map(|j| spread(van_der_corput(i, PRIMES[j % PRIMES.len()]))).collect());
        }
    }
    for ar in [0, 1] {
        let Some(less) = lessened(orders, ar, 1) else { continue };
        let mut factors: Vec<(Vec<f64>, Vec<f64>)> = Vec::new();
        for (a, m) in [(0.5, 0.8), (0.8, 0.5), (0.8, on(criterion)), (0.95, on(criterion)), (0.95, 0.85), (0.98, 0.95)] {
            factors.extend([1.0, -1.0].map(|s| (vec![s * a], vec![s * m])));
        }
        for x in [vec![0.0; less.count()]].into_iter().chain(bases(&less)) {
            out.extend(factors.iter().filter_map(|(a, m)| with_factors(&less, &x, ar, a, m)));
        }
    }
    out
}

/// How near the unit circle a moving average factor starts: beside it, but for least squares.
fn on(criterion: Criterion) -> f64 {
    if criterion == Criterion::Likelihood { 0.999 } else { 0.97 }
}

/// The orders with `size` terms fewer in both plain parts (`ar` 0) or both seasonal ones (1).
fn lessened(orders: &Orders, ar: usize, size: usize) -> Option<Orders> {
    let mut o = *orders;
    let (a, m) = if ar == 0 { (&mut o.p, &mut o.q) } else { (&mut o.sp, &mut o.sq) };
    *a = a.checked_sub(size)?;
    *m = m.checked_sub(size)?;
    Some(o)
}

/// The point `x` of a smaller model with a factor more in its autoregressive part `ar` and one in the
/// moving average part beside it.
fn with_factors(orders: &Orders, x: &[f64], ar: usize, a: &[f64], m: &[f64]) -> Option<Vec<f64>> {
    let parts: Option<Vec<Vec<f64>>> = orders
        .blocks()
        .iter()
        .enumerate()
        .map(|(i, b)| {
            let own = &x[b.start..b.start + b.len];
            if i == ar {
                times(own, a)
            } else if i == ar + 2 {
                times(own, m)
            } else {
                Some(own.to_vec())
            }
        })
        .collect();
    parts.map(|parts| parts.concat())
}

/// Starts for a cycle in both parts that nearly cancels, about each base given: the likelihood has a
/// narrow peak at each cycle the series happens to hold, about 2π/n wide, so the frequencies are
/// scanned as a periodogram's are, and the lowest places along them are the starts.
fn cycles(
    orders: &Orders,
    criterion: Criterion,
    many: usize,
    bases: &dyn Fn(&Orders) -> Vec<Vec<f64>>,
    height: &dyn Fn(&[f64]) -> Option<f64>,
) -> Vec<Vec<f64>> {
    let one = on(criterion);
    // Each start with its height, which parts hold the cycle and where along the scan it lies.
    let mut low: Vec<(f64, usize, usize, Vec<f64>)> = Vec::new();
    for ar in [0, 1] {
        let Some(less) = lessened(orders, ar, 2) else { continue };
        for x in [vec![0.0; less.count()]].into_iter().chain(bases(&less)) {
            for (a, m) in [(0.9, one), (0.98, one), (0.98, 0.9)] {
                let scan: Vec<Option<(f64, Vec<f64>)>> = (0..many)
                    .map(|i| {
                        let w = std::f64::consts::PI * (i as f64 + 0.5) / many as f64;
                        let own = |r: f64| [2.0 * r * w.cos(), -r * r];
                        let y = with_factors(&less, &x, ar, &own(a), &own(m))?;
                        height(&y).map(|f| (f, y))
                    })
                    .collect();
                let at = |i: Option<usize>| i.and_then(|i| scan.get(i)?.as_ref()).map_or(f64::INFINITY, |(f, _)| *f);
                for (i, place) in scan.iter().enumerate() {
                    if let Some((f, y)) = place
                        && *f <= at(i.checked_sub(1))
                        && *f < at(Some(i + 1))
                    {
                        low.push((*f, ar, i, y.clone()));
                    }
                }
            }
        }
    }
    low.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<(f64, usize, usize, Vec<f64>)> = Vec::new();
    for one in low {
        if !out.iter().any(|o| o.1 == one.1 && o.2.abs_diff(one.2) < 2) {
            out.push(one);
        }
    }
    out.into_iter().map(|o| o.3).collect()
}

/// A smaller model's points with the partial it lacks at 0 and to either side.
pub fn widened(orders: &Orders, bases: &dyn Fn(&Orders) -> Vec<Vec<f64>>) -> Vec<Vec<f64>> {
    let mut out = Vec::new();
    for b in 0..4 {
        let mut o = *orders;
        let own = [&mut o.p, &mut o.sp, &mut o.q, &mut o.sq].into_iter().nth(b);
        let Some(own) = own.filter(|own| **own > 0) else { continue };
        *own -= 1;
        for x in bases(&o) {
            let at = o.blocks()[b].start + o.blocks()[b].len;
            for r in [0.0, 0.5, -0.5] {
                let mut y = x.clone();
                y.insert(at, r);
                out.push(y);
            }
        }
    }
    out
}

/// How hard to search: how many points to look at, how many of the best Newton's method is run from,
/// and how much work its steps may take in all, in values filtered, before no further start is tried.
#[derive(Clone, Copy, Debug)]
pub struct Effort {
    pub points: usize,
    pub starts: usize,
    pub work: u64,
}

/// Where the search came to rest.
#[derive(Clone, Debug, Default)]
pub struct Found {
    /// The places that are least about them, the lowest first.
    pub points: Vec<Point>,
    /// The lowest height at which a search was still falling toward the edge of the stationary
    /// region, where the model's parts cancel.
    pub ran: Option<f64>,
}

/// The search from the starts given, from what `bases` knows of smaller models, and from the best of
/// many points.
pub fn search(
    orders: &Orders,
    series: &Series,
    criterion: Criterion,
    given: &[Vec<f64>],
    bases: &dyn Fn(&Orders) -> Vec<Vec<f64>>,
    effort: Effort,
) -> Found {
    let k = orders.count();
    let height = |x: &[f64]| evaluate(orders, series, x, Space::Partials, criterion, 0).map(|v| v.f);
    let mut found = Found::default();
    if k == 0 {
        found.points = height(&[]).map(|f| Point { partials: Vec::new(), f }).into_iter().collect();
        return found;
    }
    let mut work = 0;
    let mut from = |x: &[f64]| {
        if work >= effort.work && !found.points.is_empty() {
            return;
        }
        match descend(orders, series, criterion, x, &found.points, &mut work) {
            End::Settled(point) => {
                let same =
                    |a: &Point| a.partials.iter().zip(&point.partials).all(|(a, b)| (a - b).abs() < 1e-5) && (a.f - point.f).abs() < 1e-6;
                if !found.points.iter().any(same) {
                    found.points.push(point);
                    found.points.sort_by(|a, b| a.f.total_cmp(&b.f));
                }
            }
            End::Ran(f) => found.ran = Some(found.ran.map_or(f, |g| g.min(f))),
            End::Nowhere => {}
        }
    };
    // One start that would lead where another has is enough.
    let mut used: Vec<Vec<f64>> = Vec::new();
    let distance = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(a, b)| (a - b) * (a - b)).sum::<f64>().sqrt();
    let mut own: Vec<(f64, Vec<f64>)> = widened(orders, bases).into_iter().filter_map(|x| height(&x).map(|f| (f, x))).collect();
    own.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut all: Vec<(f64, Vec<f64>)> =
        pool(orders, criterion, effort.points, bases).into_iter().filter_map(|x| height(&x).map(|f| (f, x))).collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    for x in given {
        used.push(x.clone());
        from(x);
    }
    let scan = series.len().min(effort.points).max(24);
    let cycles: Vec<(f64, Vec<f64>)> =
        cycles(orders, criterion, scan, bases, &height).into_iter().take(effort.starts.div_ceil(3)).map(|x| (0.0, x)).collect();
    // The likeliest first, since the work allowed may end before the last. The cycles' peaks are
    // narrow, so none of their starts is taken for another.
    for (list, most, apart) in [(own, effort.starts.div_ceil(2), 0.2), (cycles, effort.starts, 0.0), (all, effort.starts, 0.2)] {
        let mut left = most;
        for (_, x) in list {
            if left == 0 {
                break;
            }
            if used.iter().any(|a| distance(a, &x) < apart * (k as f64).sqrt()) {
                continue;
            }
            left -= 1;
            from(&x);
            if apart > 0.0 {
                used.push(x);
            }
        }
    }
    if criterion == Criterion::LeastSquares {
        // The sum of squares can fall away to the edge past a low place in the middle, where the lowest
        // starts do not lead: a few points spread over the middle do.
        for i in 1..=effort.starts.div_ceil(3) {
            from(&(0..k).map(|j| 1.6 * van_der_corput(i, PRIMES[j % PRIMES.len()]) - 0.8).collect::<Vec<_>>());
        }
    }
    // The faces: each moving average partial of the best point moved to ±1.
    if criterion == Criterion::Likelihood
        && let Some(best) = found.points.first().cloned()
    {
        let mut faces = Vec::new();
        for (i, _) in orders.averages().iter().enumerate().filter(|(_, a)| **a) {
            for end in [1.0, -1.0] {
                let mut x = best.partials.clone();
                x[i] = end;
                if x != best.partials && height(&x).is_some_and(|f| f < best.f) {
                    faces.push(x);
                }
            }
        }
        let mut more = search_from(orders, series, criterion, &faces);
        found.points.append(&mut more);
        found.points.sort_by(|a, b| a.f.total_cmp(&b.f));
    }
    found
}

/// The leasts reached from the starts given alone.
pub fn search_from(orders: &Orders, series: &Series, criterion: Criterion, given: &[Vec<f64>]) -> Vec<Point> {
    let mut out: Vec<Point> = given
        .iter()
        .filter_map(|x| match descend(orders, series, criterion, x, &[], &mut 0) {
            End::Settled(point) => Some(point),
            _ => None,
        })
        .collect();
    out.sort_by(|a, b| a.f.total_cmp(&b.f));
    out
}

// ----- the fit -----

/// A model fitted: the criterion's least point to a double's last digits, with what is known of it.
#[derive(Clone, Debug)]
pub struct Fit {
    pub orders: Orders,
    pub criterion: Criterion,
    pub partials: Vec<f64>,
    /// Whether each partial was free: false for one of a moving average held at ±1, a root on the
    /// unit circle.
    pub free: Vec<bool>,
    /// n ln S + ln|Ω|, or n ln S.
    pub f: f64,
    /// S, the sum of squares of the standardized prediction errors, and ln|Ω|.
    pub ss: f64,
    pub log_det: f64,
    /// μ̂ in the series' units (0 without a constant).
    pub mean: f64,
    /// φ, Φ, θ, Θ.
    pub coefficients: Vec<f64>,
    /// The covariance of the coefficients, then (with a constant) of the mean; in units of the
    /// series.
    pub covariance: Vec<Vec<f64>>,
    /// The derivatives of the coefficients and the mean in (r, u), whose covariance is diagonal in
    /// blocks; kept for the constant's standard error.
    spread: Vec<Vec<f64>>,
}

/// The lower Cholesky factor of a symmetric matrix, or None where it is not positive definite.
fn cholesky(a: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    let n = a.len();
    let mut l = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..=i {
            let mut sum = a[i][j];
            for (x, y) in l[i][..j].iter().zip(&l[j][..j]) {
                sum -= x * y;
            }
            if i == j {
                if !(sum > 1e-14 * a[i][i].abs() && sum.is_finite()) {
                    return None;
                }
                l[i][i] = sum.sqrt();
            } else {
                l[i][j] = sum / l[j][j];
            }
        }
    }
    Some(l)
}

/// L⁻¹b.
fn forward(l: &[Vec<f64>], b: &[f64]) -> Vec<f64> {
    let mut x: Vec<f64> = Vec::with_capacity(b.len());
    for (i, b) in b.iter().enumerate() {
        let sum: f64 = l[i][..i].iter().zip(&x).map(|(a, b)| a * b).sum();
        x.push((b - sum) / l[i][i]);
    }
    x
}

/// L⁻ᵀb.
fn backward(l: &[Vec<f64>], b: &[f64]) -> Vec<f64> {
    let n = b.len();
    let mut x = vec![0.0; n];
    for i in (0..n).rev() {
        let sum: f64 = (i + 1..n).map(|j| l[j][i] * x[j]).sum();
        x[i] = (b[i] - sum) / l[i][i];
    }
    x
}

/// The most work (values × state × derivatives) the last derivatives are taken in double-double
/// for; past it their first derivatives alone are, which the estimates rest on.
const EXACT_WORK: usize = 3_000_000;

/// The fit at a place the search came to rest: the last of Newton's steps, with the gradient in
/// double-double arithmetic. None where the gradient does not vanish there or the criterion is not
/// a least.
pub fn polish(orders: &Orders, series: &Series, criterion: Criterion, point: &Point) -> Option<Fit> {
    let k = orders.count();
    let averages = orders.averages();
    let mut x = point.partials.clone();
    let mut free = vec![true; k];
    // A moving average's partial within a millionth of ±1 stands at ±1 if the criterion is no
    // higher there, in double-double: a double's own rounding beside the circle can reach 1e-8.
    for i in 0..k {
        if criterion == Criterion::Likelihood && averages[i] && x[i].abs() > 1.0 - 1e-6 {
            let mut y = x.clone();
            y[i] = x[i].signum();
            let height = |x: &[f64]| evaluate_exactly(orders, series, x, Space::Partials, criterion, 0).map(|v| v.f);
            if x[i].abs() == 1.0 || height(&y)? <= height(&x)? + 1e-9 {
                x = y;
                free[i] = false;
            }
        }
    }
    let own: Vec<usize> = (0..k).filter(|&i| free[i]).collect();
    let values = series.len() * (orders.state() + 1);
    let exact = values * (1 + k + k * (k + 1) / 2) <= EXACT_WORK;
    let mut left = f64::INFINITY;
    let mut rest = vec![0.0; own.len()];
    for round in 0..12 {
        let g = evaluate_exactly(orders, series, &x, Space::Partials, criterion, 1)?.gradient;
        let h = evaluate(orders, series, &x, Space::Partials, criterion, 2)?.hessian;
        let block: Vec<Vec<f64>> = own.iter().map(|&i| own.iter().map(|&j| h[i][j].to_f64()).collect()).collect();
        let l = cholesky(&block)?;
        let half = forward(&l, &own.iter().map(|&i| g[i].to_f64()).collect::<Vec<_>>());
        rest = backward(&l, &half).iter().map(|s| -s).collect();
        let size = rest.iter().fold(0.0f64, |a, s| a.max(s.abs()));
        if size < 1e-17 || (round > 1 && size > 0.3 * left) {
            left = left.min(size);
            break;
        }
        left = size;
        let next: Vec<f64> = own.iter().zip(&rest).map(|(&i, s)| x[i] + s).collect();
        if next.iter().any(|y| y.abs() >= 1.0) || next.iter().zip(&own).all(|(y, &i)| *y == x[i]) {
            break;
        }
        for (y, &i) in next.iter().zip(&own) {
            x[i] = *y;
        }
        rest = vec![0.0; own.len()];
    }
    if !own.is_empty() && left > 1e-7 {
        return None;
    }
    let v = if exact {
        evaluate_exactly(orders, series, &x, Space::Partials, criterion, 2)?
    } else {
        let mut v = evaluate_exactly(orders, series, &x, Space::Partials, criterion, 1)?;
        v.hessian = evaluate(orders, series, &x, Space::Partials, criterion, 2)?.hessian;
        v
    };
    // The step still to go, smaller than x's own rounding, is added to what is worked out from x.
    let mut last = vec![0.0; k];
    if exact {
        let block: Vec<Vec<f64>> = own.iter().map(|&i| own.iter().map(|&j| v.hessian[i][j].to_f64()).collect()).collect();
        let l = cholesky(&block)?;
        rest = backward(&l, &forward(&l, &own.iter().map(|&i| v.gradient[i].to_f64()).collect::<Vec<_>>())).iter().map(|s| -s).collect();
    }
    for (s, &i) in rest.iter().zip(&own) {
        last[i] = *s;
    }
    // Beside the edge of the region the step must be small beside the distance to it: else the search
    // stopped on its way out, at no least.
    let open = |i: usize| criterion == Criterion::LeastSquares || !averages[i];
    if last.iter().any(|s| s.abs() > 1e-7) || (0..k).any(|i| open(i) && last[i].abs() > 1e-6 * (1.0 - x[i].abs())) {
        return None;
    }
    let moved = |value: Dd, slope: &[Dd]| slope.iter().zip(&last).fold(value, |sum, (d, s)| sum + d.mul_f64(*s)).to_f64();
    let coefficients: Vec<f64> = v.coefficients.iter().zip(&v.jacobian).map(|(c, row)| moved(*c, row)).collect();
    let mean = moved(v.mean, &v.mean_gradient);

    // The covariance: of the free partials 2H⁻¹ (H/2 is the observed information of the likelihood
    // with μ and σ² at their best; for least squares 2·MS·(∂²S)⁻¹, the same but for n/(n − k)),
    // carried to the coefficients by their derivatives, and to the mean by its own with σ²/Σe₁²/V
    // besides.
    let n = series.len() as f64;
    let count = k + usize::from(series.constant);
    let scale = if criterion == Criterion::Likelihood { 1.0 } else { n / (n - count as f64) };
    let block: Vec<Vec<f64>> = own.iter().map(|&i| own.iter().map(|&j| v.hessian[i][j].to_f64() / (2.0 * scale)).collect()).collect();
    let l = cholesky(&block)?;
    let ss = v.ss.to_f64();
    let mut spread: Vec<Vec<f64>> =
        v.jacobian.iter().map(|row| forward(&l, &own.iter().map(|&j| row[j].to_f64()).collect::<Vec<_>>())).collect();
    if series.constant {
        let mut row = forward(&l, &own.iter().map(|&j| v.mean_gradient[j].to_f64()).collect::<Vec<_>>());
        spread.iter_mut().for_each(|row| row.push(0.0));
        row.push((ss / n * scale / v.information.to_f64()).sqrt());
        spread.push(row);
    }
    let covariance = spread.iter().map(|a| spread.iter().map(|b| a.iter().zip(b).map(|(a, b)| a * b).sum()).collect()).collect();
    Some(Fit { orders: *orders, criterion, partials: x, free, f: v.f, ss, log_det: v.log_det, mean, coefficients, covariance, spread })
}

impl Fit {
    /// The constant μ·φ(1)·Φ(1), with μ measured from `origin` below the series' own 0, and the
    /// square roots its standard error and its covariances with the coefficients and the mean come
    /// from: a row like the coefficients' own.
    pub fn constant(&self, origin: f64) -> (f64, Vec<f64>) {
        let [ar, sar, ..] = self.orders.blocks();
        let rest = |b: Block| 1.0 - self.coefficients[b.start..b.start + b.len].iter().sum::<f64>();
        let (a, s) = (rest(ar), rest(sar));
        let mean = self.mean + origin;
        let mut row: Vec<f64> = self.spread.last().map(|m| m.iter().map(|x| x * a * s).collect()).unwrap_or_default();
        for (block, other) in [(ar, s), (sar, a)] {
            for own in &self.spread[block.start..block.start + block.len] {
                row.iter_mut().zip(own).for_each(|(r, x)| *r -= mean * other * x);
            }
        }
        (mean * a * s, row)
    }

    /// The rows whose products are the covariances: the coefficients', then the mean's.
    pub fn rows(&self) -> &[Vec<f64>] {
        &self.spread
    }

    /// −2 ln L with μ and σ² at their best, for likelihood fits.
    pub fn minus_two_log_likelihood(&self, n: usize) -> f64 {
        let n = n as f64;
        self.f + n * (1.0 + (2.0 * std::f64::consts::PI / n).ln())
    }
}

/// The one-step prediction errors about μ̂ and their variances over σ², value by value, and what is
/// needed to look past the last one.
pub struct Path {
    pub errors: Vec<Dd>,
    pub variances: Vec<f64>,
    left: Left<Dd>,
    ar: Vec<(usize, Dd)>,
    m: usize,
}

/// The way of a model through a series, with μ given.
pub fn path(orders: &Orders, series: &Series, partials: &[f64], mean: f64) -> Option<Path> {
    let jets = Jets::new(0, 0);
    let poly = polynomials::<Dd>(&jets, orders, partials, Space::Partials);
    let mut left = Left::default();
    filter(&jets, orders, &poly, &series.values, series.constant, Some(&mut left))?;
    let errors = left.steps.iter().map(|(e, u, _)| *e - u.mul_f64(mean)).collect();
    let variances = left.steps.iter().map(|(_, _, v)| v.to_f64()).collect();
    if !left.ones.is_empty() {
        for (s, u) in left.state.iter_mut().zip(&left.ones) {
            *s = *s - u.mul_f64(mean);
        }
    }
    Some(Path { errors, variances, left, ar: poly.ar.iter().map(|(lag, c)| (*lag, c[0])).collect(), m: orders.state() })
}

impl Path {
    /// The best predictions of the next `ahead` values, less μ, given every value of the path.
    pub fn predictions(&self, ahead: usize) -> Vec<Dd> {
        let mut state = self.left.state.clone();
        (0..ahead)
            .map(|_| {
                let Some(&first) = state.first() else { return Dd::ZERO };
                self.shift(&mut state);
                first
            })
            .collect()
    }

    fn shift(&self, state: &mut [Dd]) {
        let first = state[0];
        state.copy_within(1.., 0);
        state[self.m - 1] = Dd::ZERO;
        for (lag, c) in &self.ar {
            state[lag - 1] = state[lag - 1] + *c * first;
        }
    }

    /// The variances over σ² of the errors of the next `ahead` predictions of the undifferenced
    /// series, whose differences' operator is 1 − Σ δₗBˡ; the model's parameters taken as known.
    pub fn error_variances(&self, ahead: usize, delta: &[(usize, f64)]) -> Vec<f64> {
        let m = self.m;
        let (mut variance, mut gain, mut last) = (self.left.variance, self.left.gain.clone(), self.left.last.clone());
        let mut total = vec![0.0; ahead];
        // What a unit prediction error j steps ahead does to the values after it, summed up through
        // the differences; the same for every j once the gain has settled.
        let response = |gain: &[f64], from: usize| -> Vec<f64> {
            let mut state = gain.to_vec();
            let mut out: Vec<f64> = Vec::with_capacity(ahead - from);
            for h in 0..ahead - from {
                let mut x = if h == 0 {
                    1.0
                } else if m == 0 {
                    0.0
                } else {
                    let first = state[0];
                    state.copy_within(1.., 0);
                    state[m - 1] = 0.0;
                    for (lag, c) in &self.ar {
                        state[lag - 1] += c.to_f64() * first;
                    }
                    first
                };
                for (lag, d) in delta.iter().filter(|(lag, _)| *lag <= h) {
                    x += d * out[h - lag];
                }
                out.push(x);
            }
            out
        };
        let add = |total: &mut [f64], out: &[f64], from: usize, v: f64| {
            for (t, x) in total[from..].iter_mut().zip(out) {
                *t += x * x * v;
            }
        };
        let mut j = 0;
        while j < ahead {
            let own: Vec<f64> = gain.iter().map(|k| (*k / variance).to_f64()).collect();
            let out = response(&own, j);
            let settled = last.iter().all(|x| x.to_f64().abs() < 1e-16);
            if settled {
                for from in j..ahead {
                    add(&mut total, &out, from, variance.to_f64());
                }
                break;
            }
            add(&mut total, &out, j, variance.to_f64());
            // The filter's own step.
            let h = last[0];
            let ratio = -(h / variance);
            self.shift(&mut last);
            let before = gain.clone();
            for (k, l) in gain.iter_mut().zip(&last) {
                *k = *k + *l * ratio;
            }
            for (l, k) in last.iter_mut().zip(&before) {
                *l = *l + *k * ratio;
            }
            variance = variance + h * ratio;
            j += 1;
        }
        total
    }
}

/// The inverse roots G of 1 − Σ cᵢBⁱ = Π(1 − GᵢB), as (real, imaginary), by Aberth's simultaneous
/// iteration; a coefficient list of zeros gives zeros.
pub fn inverse_roots(coefficients: &[f64]) -> Vec<(f64, f64)> {
    let n = coefficients.len();
    // x^n − c₁x^(n−1) − … − c_n.
    let value = |(x, y): (f64, f64)| {
        let (mut p, mut d) = ((1.0, 0.0), (0.0, 0.0));
        for c in coefficients {
            d = (d.0 * x - d.1 * y + p.0, d.0 * y + d.1 * x + p.1);
            p = (p.0 * x - p.1 * y - c, p.0 * y + p.1 * x);
        }
        (p, d)
    };
    let divide = |a: (f64, f64), b: (f64, f64)| {
        let size = b.0 * b.0 + b.1 * b.1;
        ((a.0 * b.0 + a.1 * b.1) / size, (a.1 * b.0 - a.0 * b.1) / size)
    };
    let radius = coefficients.iter().enumerate().map(|(i, c)| c.abs().powf(1.0 / (i + 1) as f64)).fold(0.0, f64::max);
    if radius == 0.0 {
        return vec![(0.0, 0.0); n];
    }
    let mut z: Vec<(f64, f64)> = (0..n)
        .map(|i| {
            let angle = 0.7 + 2.0 * std::f64::consts::PI * i as f64 / n as f64;
            (radius * angle.cos(), radius * angle.sin())
        })
        .collect();
    for _ in 0..200 {
        let mut most = 0.0f64;
        for i in 0..n {
            let (p, d) = value(z[i]);
            if p == (0.0, 0.0) {
                continue;
            }
            let step = divide(p, d);
            let mut sum = (0.0, 0.0);
            for (j, other) in z.iter().enumerate() {
                if j != i {
                    let one = divide((1.0, 0.0), (z[i].0 - other.0, z[i].1 - other.1));
                    sum = (sum.0 + one.0, sum.1 + one.1);
                }
            }
            let below = (1.0 - (step.0 * sum.0 - step.1 * sum.1), -(step.0 * sum.1 + step.1 * sum.0));
            let step = divide(step, below);
            if step.0.is_finite() && step.1.is_finite() {
                z[i] = (z[i].0 - step.0, z[i].1 - step.1);
                most = most.max(step.0.hypot(step.1));
            }
        }
        if most <= 1e-15 * radius {
            break;
        }
    }
    for root in &mut z {
        if root.1.abs() <= 1e-12 * radius {
            root.1 = 0.0;
        }
    }
    z.sort_by(|a, b| b.0.hypot(b.1).total_cmp(&a.0.hypot(a.1)));
    z
}

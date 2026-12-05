//! Root finding: SciPy's `optimize.brentq`, which v1's probability plot uses for the Weibull
//! maximum likelihood fit, translated step for step so it lands on the same root.

/// A root, and how the search went.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Root {
    pub root: f64,
    /// Whether the bracket shrank to the tolerance (SciPy's `converged`); if not, `root` is the
    /// last estimate, where SciPy raises an error unless `disp=False`.
    pub converged: bool,
    pub iterations: usize,
    pub function_calls: usize,
}

/// Why there is no root, as SciPy's `ValueError`s.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RootError {
    /// f(a) and f(b) have the same sign.
    SameSign,
    /// `xtol` is not above 0, or `rtol` is below 4ε.
    Tolerance,
    /// The function gave NaN.
    NotANumber,
}

/// A root of `f` between `a` and `b`, where f changes sign, to within `xtol + rtol·|root|`, in at
/// most `maxiter` iterations: Brent's method (1973), a translation of SciPy's brentq.c
/// (scipy/optimize/Zeros/brentq.c) with the checks of its Python wrapper (a NaN tolerance is
/// refused here, where SciPy would carry on).
pub fn brentq(mut f: impl FnMut(f64) -> f64, a: f64, b: f64, xtol: f64, rtol: f64, maxiter: usize) -> Result<Root, RootError> {
    if xtol.is_nan() || xtol <= 0.0 || rtol.is_nan() || rtol < 4.0 * f64::EPSILON {
        return Err(RootError::Tolerance);
    }
    // Each iteration calls the function once, after the two ends: SciPy counts the calls so.
    let mut call = |x: f64| {
        let y = f(x);
        if y.is_nan() { Err(RootError::NotANumber) } else { Ok(y) }
    };
    let (mut xpre, mut xcur) = (a, b);
    let (mut xblk, mut fblk, mut spre, mut scur) = (0.0, 0.0, 0.0, 0.0);
    let mut fpre = call(xpre)?;
    let mut fcur = call(xcur)?;
    let done =
        |root: f64, converged: bool, iterations: usize, calls: usize| Ok(Root { root, converged, iterations, function_calls: calls });
    if fpre == 0.0 {
        return done(xpre, true, 0, 2);
    }
    if fcur == 0.0 {
        return done(xcur, true, 0, 2);
    }
    if fpre.is_sign_negative() == fcur.is_sign_negative() {
        return Err(RootError::SameSign);
    }
    let mut iterations = 0;
    for _ in 0..maxiter {
        iterations += 1;
        if fpre != 0.0 && fcur != 0.0 && fpre.is_sign_negative() != fcur.is_sign_negative() {
            xblk = xpre;
            fblk = fpre;
            spre = xcur - xpre;
            scur = spre;
        }
        if fblk.abs() < fcur.abs() {
            xpre = xcur;
            xcur = xblk;
            xblk = xpre;
            fpre = fcur;
            fcur = fblk;
            fblk = fpre;
        }
        let delta = (xtol + rtol * xcur.abs()) / 2.0;
        let sbis = (xblk - xcur) / 2.0;
        if fcur == 0.0 || sbis.abs() < delta {
            return done(xcur, true, iterations, 2 + iterations - 1);
        }
        if spre.abs() > delta && fcur.abs() < fpre.abs() {
            let stry = if xpre == xblk {
                // Interpolate.
                -fcur * (xcur - xpre) / (fcur - fpre)
            } else {
                // Extrapolate.
                let dpre = (fpre - fcur) / (xpre - xcur);
                let dblk = (fblk - fcur) / (xblk - xcur);
                -fcur * (fblk * dblk - fpre * dpre) / (dblk * dpre * (fblk - fpre))
            };
            if 2.0 * stry.abs() < spre.abs().min(3.0 * sbis.abs() - delta) {
                // A good short step.
                spre = scur;
                scur = stry;
            } else {
                spre = sbis;
                scur = sbis;
            }
        } else {
            spre = sbis;
            scur = sbis;
        }
        xpre = xcur;
        fpre = fcur;
        if scur.abs() > delta {
            xcur += scur;
        } else {
            xcur += if sbis > 0.0 { delta } else { -delta };
        }
        fcur = call(xcur)?;
    }
    done(xcur, false, iterations, 2 + iterations)
}

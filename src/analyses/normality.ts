// Stat › Basic Statistics › Normality test: one column against a normal distribution with its own
// mean and standard deviation, by Anderson-Darling, Ryan-Joiner or Kolmogorov-Smirnov, with a
// normal probability plot. Python computes every number; ./normalityView.ts draws them.
import type { Worksheet } from '../data/worksheet'
import type { PythonScript } from '../engine/protocol'
import { dataDecimals, pythonValues, variableName } from './descriptive'

export const NORMALITY_TESTS = ['ad', 'rj', 'ks'] as const
export type NormalityTest = (typeof NORMALITY_TESTS)[number]

/** A p-value, or a bound when it lies beyond what the method can tell (shown as <0.005 or >0.100). */
export interface PValue {
  value: number
  bound: '<' | '>' | null
}

export interface NormalityResult {
  kind: 'normality'
  test: NormalityTest
  name: string
  /** Decimals of the data; statistics show two more. */
  decimals: number
  n: number
  missing: number
  mean: number | null
  stdev: number | null
  /** A² (Anderson-Darling), R (Ryan-Joiner) or D (Kolmogorov-Smirnov); null with fewer than 3 values or no spread. */
  statistic: number | null
  p: PValue | null
  /** The values in order, and the percent of the normal distribution each is plotted at. */
  sorted: number[]
  percent: number[]
}

const CODE = (name: string, values: string, test: NormalityTest) => `# Normality test, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3 and NumPy; draws the probability plot if Matplotlib is installed.
import math
from statistics import NormalDist

import numpy as np

nan = float("nan")
normal = NormalDist()

# The column tested; nan marks a missing value (*).
name = ${JSON.stringify(name)}
values = [
${values}
]
# "ad" Anderson-Darling, "rj" Ryan-Joiner, "ks" Kolmogorov-Smirnov.
test = "${test}"


def tails(z):
    """P(Z <= z) and P(Z > z) for a standard normal Z, each accurate far out in its own tail."""
    lower = np.array([0.5 * math.erfc(-v / math.sqrt(2)) for v in z])
    upper = np.array([0.5 * math.erfc(v / math.sqrt(2)) for v in z])
    return lower, upper


def anderson_darling(x, mean, sd):
    """A² against a normal with the sample mean and standard deviation (x in order)."""
    n = x.size
    lower, upper = tails((x - mean) / sd)
    i = np.arange(1, n + 1)
    return -n - np.sum((2 * i - 1) * (np.log(lower) + np.log(upper[::-1]))) / n


def anderson_darling_p(a2, n):
    """The p-value of A², from A*² = A²(1 + 0.75/n + 2.25/n²) (D'Agostino and Stephens, 1986, table 4.9)."""
    a = a2 * (1 + 0.75 / n + 2.25 / n**2)
    if a >= 0.6:
        p = math.exp(1.2937 - 5.709 * a + 0.0186 * a**2)
    elif a > 0.34:
        p = math.exp(0.9177 - 4.279 * a - 1.38 * a**2)
    elif a > 0.2:
        p = 1 - math.exp(-8.318 + 42.796 * a - 59.938 * a**2)
    else:
        p = 1 - math.exp(-13.436 + 101.14 * a - 223.73 * a**2)
    # Below 0.005 the approximation is too rough to give more than a bound.
    return (0.005, "<") if p < 0.005 else (min(p, 1.0), None)


def ryan_joiner(x):
    """R, the correlation between the data in order and their normal scores Φ⁻¹((i − 3/8)/(n + 1/4)),
    where tied values share the average of their ranks i."""
    n = x.size
    rank = np.arange(1, n + 1, dtype=float)
    start = 0
    for end in range(1, n + 1):
        if end == n or x[end] != x[start]:
            rank[start:end] = (start + 1 + end) / 2
            start = end
    scores = np.array([normal.inv_cdf(p) for p in (rank - 0.375) / (n + 0.25)])
    return np.corrcoef(x, scores)[0, 1]


def ryan_joiner_p(r, n):
    """The p-value of R, interpolated between its critical values for 10%, 5% and 1%."""
    root = math.sqrt(n)
    if n < 50:
        # Ryan and Joiner (1976).
        c10 = 1.0071 - 0.1371 / root - 0.3682 / n + 0.7780 / n**2
        c05 = 1.0063 - 0.1288 / root - 0.6118 / n + 1.3505 / n**2
        c01 = 0.9963 - 0.0211 / root - 1.4106 / n + 3.1791 / n**2
    else:
        # For larger samples, where the first formulas drift (they pass 1 near n = 1000).
        c10 = 0.999878 - 0.0009991 / root - 1.26149 / n + 2.22173 / n**1.5
        c05 = 0.999494 + 0.0177805 / root - 1.77265 / n + 3.55823 / n**1.5
        c01 = 0.999040 + 0.0362180 / root - 2.52631 / n + 4.36612 / n**1.5
    if r > c10:
        return 0.10, ">"
    if r < c01:
        return 0.01, "<"
    if r >= c05:
        return 0.05 + 0.05 * (r - c05) / (c10 - c05), None
    return 0.01 + 0.04 * (r - c01) / (c05 - c01), None


def kolmogorov_smirnov(x, mean, sd):
    """D, the largest gap between the data's step function and the fitted normal (Lilliefors, 1967)."""
    n = x.size
    f, _ = tails((x - mean) / sd)
    i = np.arange(1, n + 1)
    return max(np.max(i / n - f), np.max(f - (i - 1) / n))


# Critical values of Stephens' modified D* = D (√n − 0.01 + 0.85/√n) for a normal with estimated
# mean and standard deviation (D'Agostino and Stephens, 1986, table 4.7).
KS_TABLE = [(0.15, 0.775), (0.10, 0.819), (0.05, 0.895), (0.025, 0.955), (0.01, 1.035)]


def kolmogorov_smirnov_p(d, n):
    """The p-value of D, interpolated in Stephens' table."""
    star = d * (math.sqrt(n) - 0.01 + 0.85 / math.sqrt(n))
    if star < KS_TABLE[0][1]:
        return KS_TABLE[0][0], ">"
    if star > KS_TABLE[-1][1]:
        return KS_TABLE[-1][0], "<"
    for (p1, c1), (p2, c2) in zip(KS_TABLE, KS_TABLE[1:]):
        if c1 <= star <= c2:
            return p1 + (p2 - p1) * (star - c1) / (c2 - c1), None


x = np.array(values, dtype=float)
data = np.sort(x[~np.isnan(x)])
n = data.size
mean = data.mean() if n else nan
mean += (data - mean).mean() if n else 0
sd = math.sqrt(np.sum((data - mean) ** 2) / (n - 1)) if n > 1 else nan
statistic, (p, bound) = nan, (nan, None)
if n >= 3 and sd > 0:
    if test == "ad":
        statistic = anderson_darling(data, mean, sd)
        p, bound = anderson_darling_p(statistic, n)
    elif test == "rj":
        statistic = ryan_joiner(data)
        p, bound = ryan_joiner_p(statistic, n)
    else:
        statistic = kolmogorov_smirnov(data, mean, sd)
        p, bound = kolmogorov_smirnov_p(statistic, n)

# The probability plot: each value at its median rank (i − 0.3)/(n + 0.4), on a normal scale.
percent = 100 * (np.arange(1, n + 1) - 0.3) / (n + 0.4)

result = {
    "N": n,
    "N*": x.size - n,
    "Mean": mean,
    "StDev": sd,
    "statistic": statistic,
    "p": p,
    "bound": bound,
    "sorted": data,
    "percent": percent,
}

label = {"ad": "AD", "rj": "RJ", "ks": "KS"}[test]
shown = "*" if math.isnan(p) else f"{bound or ''}{p:.3f}"
print(f"{name}: N {n}, mean {mean:.6g}, StDev {sd:.6g}, {label} {statistic:.4f}, P-value {shown}")

try:
    import matplotlib.pyplot as plt
except ImportError:
    plt = None
if plt is not None and n >= 3 and sd > 0:
    z = np.array([normal.inv_cdf(q / 100) for q in percent])
    fig, ax = plt.subplots()
    ax.plot(data, z, "o")
    ax.plot([data[0], data[-1]], [(data[0] - mean) / sd, (data[-1] - mean) / sd])
    ticks = [1, 5, 10, 20, 30, 50, 70, 80, 90, 95, 99]
    ax.set_yticks([normal.inv_cdf(t / 100) for t in ticks], [str(t) for t in ticks])
    ax.set_xlabel(name)
    ax.set_ylabel("Percent")
    ax.set_title(f"Probability plot of {name}")
    plt.show()
`

/** The Python that tests one column for normality, with its data written in. */
export function normalityScript(worksheet: Worksheet, column: number, test: NormalityTest): { script: PythonScript; meta: NormalityMeta } {
  const name = variableName(worksheet, column)
  const values = worksheet.columns[column]?.values ?? []
  return { script: { code: CODE(name, pythonValues(values), test), packages: ['numpy'] }, meta: { name, decimals: dataDecimals(values), test } }
}

export interface NormalityMeta {
  name: string
  decimals: number
  test: NormalityTest
}

const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null
const isNumber = (value: unknown): value is number => typeof value === 'number' && Number.isFinite(value)
const isStat = (value: unknown): value is number | null => value === null || isNumber(value)
const isCount = (value: unknown): value is number => Number.isInteger(value) && (value as number) >= 0
const isNumbers = (value: unknown): value is number[] => Array.isArray(value) && value.every(isNumber)

/** The engine's result for the column; null if it is not what the script returns. */
export function readNormality(value: unknown, meta: NormalityMeta): NormalityResult | null {
  if (!isRecord(value)) return null
  const { N: n, 'N*': missing, Mean: mean, StDev: stdev, statistic, p, bound, sorted, percent } = value
  if (!isCount(n) || !isCount(missing) || !isStat(mean) || !isStat(stdev) || !isStat(statistic) || !isStat(p)) return null
  if (bound !== null && bound !== '<' && bound !== '>') return null
  if (!isNumbers(sorted) || !isNumbers(percent) || sorted.length !== n || percent.length !== n) return null
  return {
    kind: 'normality',
    ...meta,
    n,
    missing,
    mean,
    stdev,
    statistic: statistic === null || p === null ? null : statistic,
    p: statistic === null || p === null ? null : { value: p, bound },
    sorted,
    percent,
  }
}

/** Whether a value read from a project file is a complete normality result. */
export function isNormalityResult(value: unknown): value is NormalityResult {
  if (!isRecord(value) || value.kind !== 'normality') return false
  const { test, name, decimals, n, missing, mean, stdev, statistic, p, sorted, percent } = value
  const pOk = p === null || (isRecord(p) && isNumber(p.value) && (p.bound === null || p.bound === '<' || p.bound === '>'))
  return (
    (NORMALITY_TESTS as readonly unknown[]).includes(test) &&
    typeof name === 'string' &&
    isCount(decimals) &&
    (decimals as number) <= 10 &&
    isCount(n) &&
    isCount(missing) &&
    isStat(mean) &&
    isStat(stdev) &&
    isStat(statistic) &&
    pOk &&
    isNumbers(sorted) &&
    isNumbers(percent) &&
    sorted.length === n &&
    percent.length === n
  )
}

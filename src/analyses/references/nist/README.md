# NIST StRD univariate summary statistics

The nine datasets of NIST's Statistical Reference Datasets for univariate summary statistics,
as published at https://www.itl.nist.gov/div898/strd/univ/homepage.html (downloaded
2 December 2026, unchanged). Each file holds the data and its certified mean and standard
deviation. They are works of the US government and in the public domain.

| File | NIST difficulty |
| --- | --- |
| PiDigits, Lottery, Lew, Mavro, Michelso | lower |
| NumAcc1, NumAcc2 | average |
| NumAcc3, NumAcc4 | higher |

`descriptive.python.test.ts` runs StatLab's descriptive statistics on each one.

# NIST/SEMATECH e-Handbook control chart examples

Two datasets of the NIST/SEMATECH e-Handbook of Statistical Methods, section 6.3.3, downloaded
from https://www.itl.nist.gov/div898/handbook/datasets/ on 3 December 2026, unchanged:

| File | Example | Published values |
| --- | --- | --- |
| MONITOR-6_3_3_1.DAT | C chart of defects on 25 wafers ([6.3.3.1](https://www.itl.nist.gov/div898/handbook/pmc/section3/pmc331.htm)) | center 16, UCL 28, LCL 4 |
| MONITOR-6_3_3_2.DAT | P chart of 30 wafers of 50 chips ([6.3.3.2](https://www.itl.nist.gov/div898/handbook/pmc/section3/pmc332.htm)) | center 0.2313, UCL 0.4102, LCL 0.0524 |

`scripts/references/controlCharts.py` checks its own results against these published values, and
`controlCharts.python.test.ts` checks StatLab's against that script's.

# NIST StRD one-way ANOVA and linear regression

Three more datasets of NIST's Statistical Reference Datasets, downloaded from
https://www.itl.nist.gov/div898/strd/ on 3 December 2026, unchanged, with their certified values.
They sit in subfolders so the univariate test above does not pick them up.

| File | NIST difficulty | Certified values used |
| --- | --- | --- |
| anova/SiRstv.dat | lower | residual standard deviation 0.104076068334656 (the pooled standard deviation of 5 instruments, 20 degrees of freedom) |
| anova/AtmWtAg.dat | average | residual standard deviation 1.51048314446410E-05 (the pooled standard deviation of 2 instruments, 46 degrees of freedom) |
| regression/Norris.dat | lower | B0 −0.262323073774029, B1 1.00211681802045, residual standard deviation 0.884796396144373 and R² 0.999993745883712 |

`scripts/references/graphStatistics.py` checks its own results against these certified values, and
`spreadGraphs.python.test.ts` (the interval plot's pooled standard deviation) and
`relationGraphs.python.test.ts` (the scatterplot's least-squares line) check StatLab's.

# NIST/SEMATECH e-Handbook tests of means

Two datasets of the NIST/SEMATECH e-Handbook of Statistical Methods, section 1.3.5, downloaded
from https://www.itl.nist.gov/div898/handbook/datasets/ on 13 December 2026, unchanged:

| File | Example | Published values |
| --- | --- | --- |
| ZARR13.DAT | Confidence limits and a 1-sample t test of 195 heat flow meter calibrations ([1.3.5.2](https://www.itl.nist.gov/div898/handbook/eda/section3/eda352.htm)) | mean 9.261460, 95% interval (9.258242, 9.264679), T = 2611.284 against 5 |
| AUTO83B.DAT | 2-sample t test of 1983 miles per gallon, 249 U.S. against 79 Japanese cars ([1.3.5.3](https://www.itl.nist.gov/div898/handbook/eda/section3/eda353.htm)) | means 20.14458 and 30.48101, pooled standard deviation 6.34260, T = −12.62059 with 326 degrees of freedom |

`scripts/references/meansTests.py` checks its own results against these published values, and
`crates/statlab-engine/tests/means_tests.rs` checks StatLab's against that script's.

# NIST/SEMATECH e-Handbook tests of variances

Two datasets of the NIST/SEMATECH e-Handbook of Statistical Methods, section 1.3.5, downloaded
from https://www.itl.nist.gov/div898/handbook/datasets/ on 13 December 2026, unchanged:

| File | Example | Published values |
| --- | --- | --- |
| GEAR.DAT | Chi-square test of the standard deviation of 100 gear diameters against 0.1 ([1.3.5.8](https://www.itl.nist.gov/div898/handbook/eda/section3/eda358.htm)) | s = 0.006278908, T = 0.3903 with 99 degrees of freedom |
| JAHANMI2.DAT | F test of the ceramic strength of two batches, 240 values each ([1.3.5.9](https://www.itl.nist.gov/div898/handbook/eda/section3/eda359.htm)) | standard deviations 65.54909 and 61.85425, F = 1.123037 |

The e-Handbook's values come from Dataplot, whose seventh digit parts from the exact values
(0.0062789049 and 1.12303752), so the script holds them to 6 digits. `scripts/references/basicTests.py`
checks its own results against these published values, and
`crates/statlab-engine/tests/basic_tests.rs` checks StatLab's against that script's.

# NIST StRD linear regression

The rest of NIST's Statistical Reference Datasets for linear regression, downloaded from
https://www.itl.nist.gov/div898/strd/lls/lls.shtml on 20 December 2026, unchanged, with their
certified coefficients, standard deviations, residual standard deviation and R² (Norris, above,
is the eleventh):

| File | NIST difficulty | Model |
| --- | --- | --- |
| regression/Pontius.dat | lower | quadratic, 40 observations |
| regression/NoInt1.dat, regression/NoInt2.dat | average | a line through the origin |
| regression/Filip.dat | higher | a polynomial of degree 10, 82 observations |
| regression/Longley.dat | higher | 6 predictors, 16 observations |
| regression/Wampler1.dat to regression/Wampler5.dat | higher | a polynomial of degree 5, 21 observations, with errors from none to large |

`crates/statlab-core/tests/least_squares.rs` holds StatLab's least squares (Householder QR in
double-double arithmetic) to every certified value of all eleven, to at least 13 significant digits.

# NIST/SEMATECH e-Handbook fractional factorial designs

The 28 design files of the NIST/SEMATECH e-Handbook of Statistical Methods, section 5.3.3.4.7
("Summary tables of useful fractional factorial designs", Box, Hunter and Hunter's table as
Dataplot writes it), downloaded from
https://www.itl.nist.gov/div898/handbook/pri/section3/pri3347.htm on 21 December 2026, unchanged:
`designs/2TOkMp.txt` is the 2^(k−p) design of k factors, with its generators, resolution,
defining relation, confounding structure and design matrix in standard order.

`crates/statlab-data/tests/doe_design.rs` holds Stat › DOE › Factorial design's designs to them run
for run: every matrix, every resolution and the 2^(7−3) design's alias chains.

# NIST StRD nonlinear regression

The 27 data sets of NIST's Statistical Reference Datasets for nonlinear regression, downloaded from
https://www.itl.nist.gov/div898/strd/nls/nls_main.shtml on 26 December 2026, unchanged, each with
its model, two starting points, the certified estimates with their standard deviations, the
residual sum of squares and the residual standard deviation (11 digits each):

| NIST difficulty | Files in nonlinear/ |
| --- | --- |
| lower | Misra1a, Chwirut2, Chwirut1, Lanczos3, Gauss1, Gauss2, DanWood, Misra1b |
| average | Kirby2, Hahn1, Nelson, MGH17, Lanczos1, Lanczos2, Gauss3, Misra1c, Misra1d, Roszman1, ENSO |
| higher | MGH09, Thurber, BoxBOD, Rat42, MGH10, Eckerle4, Rat43, Bennett5 |

`crates/statlab-core/tests/curve_fit.rs` holds StatLab's nonlinear least squares to every certified
value of all 27, from both starting points and by both algorithms, to at least 10 significant
digits. From MGH17's first starting point the search ends at the
same least squares with the curve's two exponential terms exchanged. Rat43's file gives 9 degrees
of freedom for its 15 rows and 4 parameters; its certified residual standard deviation is that of
11.

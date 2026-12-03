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

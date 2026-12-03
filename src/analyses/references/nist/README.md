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

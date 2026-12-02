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

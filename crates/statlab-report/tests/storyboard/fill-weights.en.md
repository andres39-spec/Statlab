# Fill weights on a two-head filler

Is the filler on target, and do its two heads fill alike? 30 jars of coffee from each head: descriptive statistics, a boxplot, Grubbs’ and Dixon’s outlier tests, a 1-sample Z test of each head against the 502 g target, Head 1’s moving average, EWMA and CUSUM charts and Pre-Control, a 2-sample t test between the heads, equivalence tests, the Wilcoxon and Mann-Whitney tests of their medians, bootstraps and a randomization test, and the tests of their spread.

*Prepared by StatLab, Ana · December 3, 2026*

*Project file: fill-weights.statlab*

## Data

| C1 Head 1 | C2 Head 2 |
| ---: | ---: |
| 503.4 | 505 |
| 504.1 | 500.1 |
| 503.4 | 501.2 |
| 500.9 | 504.9 |
| 504.3 | 502.8 |
| 503.6 | 502.8 |
| 502.1 | 501 |
| 503.8 | 499.3 |
| 503.4 | 502.1 |
| 503.3 | 502 |
| 502.9 | 500 |
| 503.7 | 500.8 |
| 501.8 | 501.7 |
| 502.7 | 500.4 |
| 502.2 | 501.7 |
| 503.8 | 501.9 |
| 503 | 501.9 |
| 502.5 | 501 |
| 501.7 | 502.7 |
| 502.5 | 503.1 |
| 502.9 | 502.3 |
| 502.5 | 500.6 |
| 504.8 | 502.9 |
| 504.4 | 501 |
| 498.8 | 503.1 |
| 500.1 | 500.2 |
| 502.6 | 503.2 |
| 502.3 | 501.8 |
| 503.2 | 499.9 |
| 503.2 | 501.3 |

## Note

*by StatLab · Jan 14, 2027, 5:00 AM*

A two-head filler puts ground coffee into jars labelled 500 g. The line aims at 502 g so that almost no jar weighs less than its label, and the checkweigher’s long record puts the filler’s standard deviation at 1.5 g. Quality pulled 30 jars from each head (Head 1 and Head 2) and weighed them.

The questions: is each head on its 502 g target, and do the two heads fill alike? Every gram above the target is coffee given away. Each note follows the result it explains: why that analysis was run and what it shows.

## Descriptive statistics

*by StatLab · Jan 14, 2027, 5:00 AM*

| Variable | N | N\* | Mean | SE Mean | StDev | Minimum | Q1 | Median | Q3 | Maximum |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Head 1 | 25 | 0 | 502.800 | 0.310 | 1.550 | 498.800 | 501.600 | 502.600 | 503.700 | 506.100 |
| Head 2 | 25 | 0 | 501.900 | 0.310 | 1.550 | 498.800 | 501.600 | 502.600 | 503.700 | 506.100 |

![Summary plot of Head 1: minimum 498.800, Q1 501.600, median 502.600, Q3 503.700, maximum 506.100, mean 502.800. Summary plot of Head 2: minimum 498.800, Q1 501.600, median 502.600, Q3 503.700, maximum 506.100, mean 501.900.](data:image/svg+xml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCA0MDAgMTg0IiB3aWR0aD0iNDAwIiBoZWlnaHQ9IjE4NCIgcm9sZT0iaW1nIiBhcmlhLWxhYmVsPSJTdW1tYXJ5IHBsb3Qgb2YgSGVhZCAxOiBtaW5pbXVtIDQ5OC44MDAsIFExIDUwMS42MDAsIG1lZGlhbiA1MDIuNjAwLCBRMyA1MDMuNzAwLCBtYXhpbXVtIDUwNi4xMDAsIG1lYW4gNTAyLjgwMC4gU3VtbWFyeSBwbG90IG9mIEhlYWQgMjogbWluaW11bSA0OTguODAwLCBRMSA1MDEuNjAwLCBtZWRpYW4gNTAyLjYwMCwgUTMgNTAzLjcwMCwgbWF4aW11bSA1MDYuMTAwLCBtZWFuIDUwMS45MDAuIiBmb250LWZhbWlseT0ic3lzdGVtLXVpLCAtYXBwbGUtc3lzdGVtLCAnU2Vnb2UgVUknLCBSb2JvdG8sIEFyaWFsLCBzYW5zLXNlcmlmIiBmb250LXNpemU9IjEzIj48dGl0bGU+U3VtbWFyeSBwbG90IG9mIEhlYWQgMTogbWluaW11bSA0OTguODAwLCBRMSA1MDEuNjAwLCBtZWRpYW4gNTAyLjYwMCwgUTMgNTAzLjcwMCwgbWF4aW11bSA1MDYuMTAwLCBtZWFuIDUwMi44MDAuIFN1bW1hcnkgcGxvdCBvZiBIZWFkIDI6IG1pbmltdW0gNDk4LjgwMCwgUTEgNTAxLjYwMCwgbWVkaWFuIDUwMi42MDAsIFEzIDUwMy43MDAsIG1heGltdW0gNTA2LjEwMCwgbWVhbiA1MDEuOTAwLjwvdGl0bGU+PHRleHQgeD0iMTYiIHk9IjE2IiBmaWxsPSIjMWIxZjI0IiBmb250LXdlaWdodD0iNjAwIj5IZWFkIDE8L3RleHQ+PGxpbmUgeDE9IjE2IiB5MT0iNjYiIHgyPSIzODQiIHkyPSI2NiIgc3Ryb2tlPSIjYjhiZWM3Ii8+PGxpbmUgeDE9IjE2IiB5MT0iNjYiIHgyPSIxNiIgeTI9IjcwIiBzdHJva2U9IiNiOGJlYzciLz48dGV4dCBkYXRhLXBhcnQ9InRpY2siIHg9IjE2IiB5PSI4MyIgZmlsbD0iIzU3NjA2YiIgdGV4dC1hbmNob3I9Im1pZGRsZSI+NDk4PC90ZXh0PjxsaW5lIHgxPSI4OS42IiB5MT0iNjYiIHgyPSI4OS42IiB5Mj0iNzAiIHN0cm9rZT0iI2I4YmVjNyIvPjx0ZXh0IGRhdGEtcGFydD0idGljayIgeD0iODkuNiIgeT0iODMiIGZpbGw9IiM1NzYwNmIiIHRleHQtYW5jaG9yPSJtaWRkbGUiPjUwMDwvdGV4dD48bGluZSB4MT0iMTYzLjIiIHkxPSI2NiIgeDI9IjE2My4yIiB5Mj0iNzAiIHN0cm9rZT0iI2I4YmVjNyIvPjx0ZXh0IGRhdGEtcGFydD0idGljayIgeD0iMTYzLjIiIHk9IjgzIiBmaWxsPSIjNTc2MDZiIiB0ZXh0LWFuY2hvcj0ibWlkZGxlIj41MDI8L3RleHQ+PGxpbmUgeDE9IjIzNi44IiB5MT0iNjYiIHgyPSIyMzYuOCIgeTI9IjcwIiBzdHJva2U9IiNiOGJlYzciLz48dGV4dCBkYXRhLXBhcnQ9InRpY2siIHg9IjIzNi44IiB5PSI4MyIgZmlsbD0iIzU3NjA2YiIgdGV4dC1hbmNob3I9Im1pZGRsZSI+NTA0PC90ZXh0PjxsaW5lIHgxPSIzMTAuNCIgeTE9IjY2IiB4Mj0iMzEwLjQiIHkyPSI3MCIgc3Ryb2tlPSIjYjhiZWM3Ii8+PHRleHQgZGF0YS1wYXJ0PSJ0aWNrIiB4PSIzMTAuNCIgeT0iODMiIGZpbGw9IiM1NzYwNmIiIHRleHQtYW5jaG9yPSJtaWRkbGUiPjUwNjwvdGV4dD48bGluZSB4MT0iMzg0IiB5MT0iNjYiIHgyPSIzODQiIHkyPSI3MCIgc3Ryb2tlPSIjYjhiZWM3Ii8+PHRleHQgZGF0YS1wYXJ0PSJ0aWNrIiB4PSIzODQiIHk9IjgzIiBmaWxsPSIjNTc2MDZiIiB0ZXh0LWFuY2hvcj0ibWlkZGxlIj41MDg8L3RleHQ+PGxpbmUgZGF0YS1wYXJ0PSJ3aGlza2VyIiB4MT0iNDUuNDQiIHkxPSI0MSIgeDI9IjE0OC40OCIgeTI9IjQxIiBzdHJva2U9IiMxZjRmYmYiIHN0cm9rZS13aWR0aD0iMS41Ii8+PGxpbmUgZGF0YS1wYXJ0PSJ3aGlza2VyIiB4MT0iMjI1Ljc2IiB5MT0iNDEiIHgyPSIzMTQuMDgiIHkyPSI0MSIgc3Ryb2tlPSIjMWY0ZmJmIiBzdHJva2Utd2lkdGg9IjEuNSIvPjxsaW5lIHgxPSI0NS40NCIgeTE9IjM1IiB4Mj0iNDUuNDQiIHkyPSI0NyIgc3Ryb2tlPSIjMWY0ZmJmIiBzdHJva2Utd2lkdGg9IjEuNSIvPjxsaW5lIHgxPSIzMTQuMDgiIHkxPSIzNSIgeDI9IjMxNC4wOCIgeTI9IjQ3IiBzdHJva2U9IiMxZjRmYmYiIHN0cm9rZS13aWR0aD0iMS41Ii8+PHJlY3QgZGF0YS1wYXJ0PSJib3giIHg9IjE0OC40OCIgeT0iMzAiIHdpZHRoPSI3Ny4yOCIgaGVpZ2h0PSIyMiIgZmlsbD0iI2UzZWFmYSIgc3Ryb2tlPSIjMWY0ZmJmIiBzdHJva2Utd2lkdGg9IjEuNSIvPjxsaW5lIGRhdGEtcGFydD0ibWVkaWFuIiB4MT0iMTg1LjI4IiB5MT0iMzAiIHgyPSIxODUuMjgiIHkyPSI1MiIgc3Ryb2tlPSIjMWY0ZmJmIiBzdHJva2Utd2lkdGg9IjIuNSIvPjxwYXRoIGRhdGEtcGFydD0ibWVhbiIgZD0iTTE5Mi42NCAzNUwxOTguNjQgNDFMMTkyLjY0IDQ3TDE4Ni42NCA0MVoiIGZpbGw9IiNiNDIzMTgiIHN0cm9rZT0iI2ZmZmZmZiIvPjx0ZXh0IHg9IjE2IiB5PSIxMDgiIGZpbGw9IiMxYjFmMjQiIGZvbnQtd2VpZ2h0PSI2MDAiPkhlYWQgMjwvdGV4dD48bGluZSB4MT0iMTYiIHkxPSIxNTgiIHgyPSIzODQiIHkyPSIxNTgiIHN0cm9rZT0iI2I4YmVjNyIvPjxsaW5lIHgxPSIxNiIgeTE9IjE1OCIgeDI9IjE2IiB5Mj0iMTYyIiBzdHJva2U9IiNiOGJlYzciLz48dGV4dCBkYXRhLXBhcnQ9InRpY2siIHg9IjE2IiB5PSIxNzUiIGZpbGw9IiM1NzYwNmIiIHRleHQtYW5jaG9yPSJtaWRkbGUiPjQ5ODwvdGV4dD48bGluZSB4MT0iODkuNiIgeTE9IjE1OCIgeDI9Ijg5LjYiIHkyPSIxNjIiIHN0cm9rZT0iI2I4YmVjNyIvPjx0ZXh0IGRhdGEtcGFydD0idGljayIgeD0iODkuNiIgeT0iMTc1IiBmaWxsPSIjNTc2MDZiIiB0ZXh0LWFuY2hvcj0ibWlkZGxlIj41MDA8L3RleHQ+PGxpbmUgeDE9IjE2My4yIiB5MT0iMTU4IiB4Mj0iMTYzLjIiIHkyPSIxNjIiIHN0cm9rZT0iI2I4YmVjNyIvPjx0ZXh0IGRhdGEtcGFydD0idGljayIgeD0iMTYzLjIiIHk9IjE3NSIgZmlsbD0iIzU3NjA2YiIgdGV4dC1hbmNob3I9Im1pZGRsZSI+NTAyPC90ZXh0PjxsaW5lIHgxPSIyMzYuOCIgeTE9IjE1OCIgeDI9IjIzNi44IiB5Mj0iMTYyIiBzdHJva2U9IiNiOGJlYzciLz48dGV4dCBkYXRhLXBhcnQ9InRpY2siIHg9IjIzNi44IiB5PSIxNzUiIGZpbGw9IiM1NzYwNmIiIHRleHQtYW5jaG9yPSJtaWRkbGUiPjUwNDwvdGV4dD48bGluZSB4MT0iMzEwLjQiIHkxPSIxNTgiIHgyPSIzMTAuNCIgeTI9IjE2MiIgc3Ryb2tlPSIjYjhiZWM3Ii8+PHRleHQgZGF0YS1wYXJ0PSJ0aWNrIiB4PSIzMTAuNCIgeT0iMTc1IiBmaWxsPSIjNTc2MDZiIiB0ZXh0LWFuY2hvcj0ibWlkZGxlIj41MDY8L3RleHQ+PGxpbmUgeDE9IjM4NCIgeTE9IjE1OCIgeDI9IjM4NCIgeTI9IjE2MiIgc3Ryb2tlPSIjYjhiZWM3Ii8+PHRleHQgZGF0YS1wYXJ0PSJ0aWNrIiB4PSIzODQiIHk9IjE3NSIgZmlsbD0iIzU3NjA2YiIgdGV4dC1hbmNob3I9Im1pZGRsZSI+NTA4PC90ZXh0PjxsaW5lIGRhdGEtcGFydD0id2hpc2tlciIgeDE9IjQ1LjQ0IiB5MT0iMTMzIiB4Mj0iMTQ4LjQ4IiB5Mj0iMTMzIiBzdHJva2U9IiMxZjRmYmYiIHN0cm9rZS13aWR0aD0iMS41Ii8+PGxpbmUgZGF0YS1wYXJ0PSJ3aGlza2VyIiB4MT0iMjI1Ljc2IiB5MT0iMTMzIiB4Mj0iMzE0LjA4IiB5Mj0iMTMzIiBzdHJva2U9IiMxZjRmYmYiIHN0cm9rZS13aWR0aD0iMS41Ii8+PGxpbmUgeDE9IjQ1LjQ0IiB5MT0iMTI3IiB4Mj0iNDUuNDQiIHkyPSIxMzkiIHN0cm9rZT0iIzFmNGZiZiIgc3Ryb2tlLXdpZHRoPSIxLjUiLz48bGluZSB4MT0iMzE0LjA4IiB5MT0iMTI3IiB4Mj0iMzE0LjA4IiB5Mj0iMTM5IiBzdHJva2U9IiMxZjRmYmYiIHN0cm9rZS13aWR0aD0iMS41Ii8+PHJlY3QgZGF0YS1wYXJ0PSJib3giIHg9IjE0OC40OCIgeT0iMTIyIiB3aWR0aD0iNzcuMjgiIGhlaWdodD0iMjIiIGZpbGw9IiNlM2VhZmEiIHN0cm9rZT0iIzFmNGZiZiIgc3Ryb2tlLXdpZHRoPSIxLjUiLz48bGluZSBkYXRhLXBhcnQ9Im1lZGlhbiIgeDE9IjE4NS4yOCIgeTE9IjEyMiIgeDI9IjE4NS4yOCIgeTI9IjE0NCIgc3Ryb2tlPSIjMWY0ZmJmIiBzdHJva2Utd2lkdGg9IjIuNSIvPjxwYXRoIGRhdGEtcGFydD0ibWVhbiIgZD0iTTE1OS41MiAxMjdMMTY1LjUyIDEzM0wxNTkuNTIgMTM5TDE1My41MiAxMzNaIiBmaWxsPSIjYjQyMzE4IiBzdHJva2U9IiNmZmZmZmYiLz48L3N2Zz4=)

*Box from Q1 to Q3 with a line at the median; a diamond at the mean; whiskers to the minimum and maximum.*

### In plain words

You asked for a summary of Head 1 and Head 2: where the values sit, how much they vary and whether any look out of place.

Head 1 has 25 values. Their average is 502.800, and their median, the middle value with half the values below it and half above, is 502.600. Their standard deviation, the typical distance of a value from the average, is 1.550: the smaller it is, the more alike the values are. The middle half of the values lies between 501.600 and 503.700, and all of them between 498.800 and 506.100.

Head 2 has 25 values. Their average is 501.900, and their median, the middle value with half the values below it and half above, is 502.600. Their standard deviation, the typical distance of a value from the average, is 1.550: the smaller it is, the more alike the values are. The middle half of the values lies between 501.600 and 503.700, and all of them between 498.800 and 506.100. The average sits well below the median: a few small values pull it down, so the median says better what a typical value is.

Next: a histogram, a chart of bars that count the values in each range, shows their shape, and a control chart, which plots them in time order, shows whether the process stayed steady while they were taken; if it did not, these numbers describe a mix of different conditions.

### The details

Head 1 has 25 values. The mean (average) is 502.800 and the median (middle value) is 502.600. They are close, so the values spread about evenly on both sides of the middle. A typical value lies about 1.550 from the mean (the standard deviation). The middle half of the values lies between 501.600 and 503.700 (Q1 and Q3), and all of them between 498.800 and 506.100. If these values are a random sample from a stable process, the process mean is between 502.160 and 503.440 with 95% confidence: the mean ± 2.064 × SE Mean, where 2.064 is the t value for 24 degrees of freedom.

Head 2 has 25 values. The mean (average) is 501.900 and the median (middle value) is 502.600. The mean is well below the median: a few low values pull it down, so the data lean to the left (left-skewed). Here the median describes a typical value better than the mean. A typical value lies about 1.550 from the mean (the standard deviation). The middle half of the values lies between 501.600 and 503.700 (Q1 and Q3), and all of them between 498.800 and 506.100. If these values are a random sample from a stable process, the process mean is between 501.260 and 502.540 with 95% confidence: the mean ± 2.064 × SE Mean, where 2.064 is the t value for 24 degrees of freedom.

The mean is the sum of the values over N; StDev is the sample standard deviation, with N − 1 in the divisor; SE Mean = StDev/√N. Q1, the median and Q3 are the quantiles at rank (N + 1)p, interpolated between neighbouring values (Hyndman and Fan's definition 6). For Head 1: SE Mean = 1.550/√25 = 0.310. For Head 2: SE Mean = 1.550/√25 = 0.310. The shape is called skewed when Pearson's 3(mean − median)/StDev passes ±0.5, with at least 10 values.

Learn more: [Descriptive statistics](<https://statlab.cc/learn/descriptive-statistics/>)

## Note

*by StatLab · Jan 14, 2027, 5:00 AM*

The numbers first (Stat › Basic Statistics › Descriptive statistics). Head 1 averages 502.797 g and Head 2 501.757 g, with standard deviations of 1.262 and 1.378 g, in line with the filler’s 1.5 g. Head 1’s lightest jar, 498.8 g, is flagged as unusually low, though still above the label.

## Boxplot

*by StatLab · Jan 14, 2027, 5:00 AM*

## Note

*by StatLab · Jan 14, 2027, 5:00 AM*

A boxplot of both columns (Graph › Boxplot) puts Head 1’s median, 502.950 g, above Head 2’s, 501.750 g, with boxes of about the same height. A picture can’t tell whether a gap of about a gram is more than chance; the tests below can.

## Outlier test

*by StatLab · Jan 14, 2027, 5:00 AM*

## Note

*by StatLab · Jan 14, 2027, 5:00 AM*

Is Head 1’s 498.8 g jar an outlier, or just the light end of the head? Grubbs’ test (Stat › Basic Statistics › Outlier test) measures the most extreme value of each column in standard deviations from its mean. Head 1’s lightest jar, 498.800 g in row 25, gives G = 3.167 and p = 0.01444: an outlier at α = 0.05. Head 2’s most extreme, 505.000 g in row 1, gives G = 2.354 and p = 0.415, not an outlier. A flag is a question, not a reason to delete: the jar stays in the tests below, and the checkweigher’s record for it is the next thing to read.

## Outlier test

*by StatLab · Jan 14, 2027, 5:00 AM*

## Note

*by StatLab · Jan 14, 2027, 5:00 AM*

Dixon’s ratio test asks the same question another way (Stat › Basic Statistics › Outlier test, Test: Dixon’s r₂₂): the gap from the extreme jar to the third-nearest, over the range with the two at the other end left out. Head 1’s 498.800 g is 2.1 g below the third-lightest jar, 500.9 g: r₂₂ = 0.382 and p = 0.0901, not an outlier at α = 0.05. Head 2’s 505.000 g gives r₂₂ = 0.360 and p = 0.130. The tests part ways because Head 1’s second-lightest jar, 500.1 g, is light too: r₂₂ looks past it by design, so that two outliers together cannot hide each other, while Grubbs’ test weighs all 30 jars through the mean and standard deviation. With 30 values Grubbs’ test is the sharper one; Dixon’s ratios are made for samples of about 3 to 25.

## 1-sample Z

*by StatLab · Jan 14, 2027, 5:00 AM*

## Note

*by StatLab · Jan 14, 2027, 5:00 AM*

Is each head on target? The 1-sample Z test (Stat › Basic Statistics › 1-sample Z) takes the filler’s known standard deviation, 1.5 g, rather than estimating it from 30 jars, and tests each head’s mean against 502 g. Head 1: Z = 2.91 and p = 0.004, with its mean between 502.2599 and 503.3334 g at 95% confidence, so it runs high. Head 2: Z = −0.89 and p = 0.374, so the data do not show it off target: its mean is between 501.2199 and 502.2934 g, which holds 502 g.

## 1-sample Z

*by StatLab · Jan 14, 2027, 5:00 AM*

## Note

*by StatLab · Jan 14, 2027, 5:00 AM*

How large an offset could 30 jars find? Power and sample size for the 1-sample Z test (Stat › Power and Sample Size › 1-sample Z), with the filler’s 1.5 g and α = 0.05, gives the chance of finding an offset in either direction: 0.446690 for 0.5 g and 0.954631 for 1 g. Head 1’s offset of about a gram was all but sure to show; an offset of half a gram in Head 2 would be missed more often than found, so its Z test says little about offsets that small.

## Moving average chart

*by StatLab · Jan 14, 2027, 5:00 AM*

## Note

*by StatLab · Jan 14, 2027, 5:00 AM*

Head 1’s 30 jars were filled one after another, so its weights can show whether it drifted off target or sat high all along. A moving average chart (Stat › Control Charts › Time-weighted charts › Moving average chart) averages each jar with the four before it, against the 502 g target and the filler’s 1.5 g. Its limits settle at 499.988 and 504.012 g, and no average passes them: a shift of half a standard deviation is too small for five jars at a time to show.

## EWMA chart

*by StatLab · Jan 14, 2027, 5:00 AM*

## Note

*by StatLab · Jan 14, 2027, 5:00 AM*

An EWMA chart (Stat › Control Charts › Time-weighted charts › EWMA chart) remembers further back: each point gives the newest jar a weight of 0.1 and the rest to all the jars before it, with limits 2.7 standard deviations of the average wide. It passes its upper limit at jars 12 and 24.

## CUSUM chart

*by StatLab · Jan 14, 2027, 5:00 AM*

## Note

*by StatLab · Jan 14, 2027, 5:00 AM*

A CUSUM chart (Stat › Control Charts › Time-weighted charts › CUSUM chart) adds up how far each jar lies above 502 g beyond an allowance of half a standard deviation. The upper sum climbs from the first jar and passes its decision limit of 6 g at jar 23, and puts Head 1’s mean at about 503.013 g: the head has run high from the start, not drifted, which is what bringing its setting down fixes.

## Pre-Control

*by StatLab · Jan 14, 2027, 5:00 AM*

## Note

*by StatLab · Jan 14, 2027, 5:00 AM*

On the line itself, an operator needs a rule simpler than a chart. Pre-Control (Stat › Dominant-Cause Tools › Pre-Control) splits the label's 497 to 507 g into zones: green from 499.5 to 504.5 g, the middle half; yellow in the outer quarters; red beyond. Taking Head 1's jars as the operator would weigh them, the first five are all green, so the head qualifies; from then on the jars come in pairs, and all 12 pairs say continue: 28 of the 30 jars are green, and the two yellows, 504.8 g and 498.8 g, each come with a green partner. The last jar waits for its pair. With the head's own spread and offset, a Cpk of 1.11, a pair calls for an adjustment 0.7787% of the time and a stop 0.1663%.

## 2-sample t

*by StatLab · Jan 14, 2027, 5:00 AM*

## Note

*by StatLab · Jan 14, 2027, 5:00 AM*

Do the two heads differ? The 2-sample t test (Stat › Basic Statistics › 2-sample t), by Welch’s method since nothing says the heads vary alike, puts Head 1 1.04 g above Head 2, with a 95% interval from 0.357 to 1.723 g. T is 3.05 with 57.56 degrees of freedom and p = 0.003: the data give strong evidence that the heads differ.

## 2-sample t

*by StatLab · Jan 14, 2027, 5:00 AM*

## Note

*by StatLab · Jan 14, 2027, 5:00 AM*

How many jars would the next comparison of the heads need? Power and sample size for the 2-sample t test (Stat › Power and Sample Size › 2-sample t) finds the smallest number from each head that gives power 0.9 at α = 0.05: 49 for a difference of 1 g, whose power is then 0.904339, and 191 for 0.5 g, power 0.901347. Halving the difference to find takes about four times the jars.

## 1-sample

*by StatLab · Jan 14, 2027, 5:00 AM*

## Note

*by StatLab · Jan 14, 2027, 5:00 AM*

The Z test found no offset in Head 2, but finding none is not showing there is none: with fewer jars any test finds nothing. The 1-sample equivalence test (Stat › Equivalence Tests › 1-sample) asks the question the other way round: is Head 2 within 1 g of the target, a limit set before weighing? Its mean minus 502 g is −0.24 g, and the 90% interval, from −0.67 to 0.18 g, lies inside ±1 g, so both one-sided tests reject (p = 0.003): Head 2 is shown to be on target within 1 g.

## 2-sample

*by StatLab · Jan 14, 2027, 5:00 AM*

## Note

*by StatLab · Jan 14, 2027, 5:00 AM*

Could the heads count as filling alike, within 1 g of each other? The 2-sample equivalence test (Stat › Equivalence Tests › 2-sample) puts Head 2 1.04 g below Head 1 (−1.04), with a 90% interval from −1.61 to −0.47 g that reaches past −1 g, and p = 0.546: the heads are not shown to be equivalent. Moving Head 1 to the target fixes this too.

## 1-sample Wilcoxon

*by StatLab · Jan 14, 2027, 5:00 AM*

## Note

*by StatLab · Jan 14, 2027, 5:00 AM*

The Z and t tests assume roughly normal weights, and Head 1 has a light jar. The 1-sample Wilcoxon test (Stat › Nonparametrics › 1-sample Wilcoxon) tests each head’s median against 502 g without that assumption, only symmetry. Head 1: p = 0.0007769, with its median between 502.500 and 503.300 g at 95.03% confidence. Head 2: p = 0.2446, with its median between 501.200 and 502.250 g. The same verdicts as the Z test: Head 1 runs high, and Head 2 shows no offset. Head 2 tests 29 jars, not 30: one weighs exactly 502 g, and the test leaves it out.

## Mann-Whitney

*by StatLab · Jan 14, 2027, 5:00 AM*

## Note

*by StatLab · Jan 14, 2027, 5:00 AM*

The Mann-Whitney test (Stat › Nonparametrics › Mann-Whitney) compares the heads by ranks: W = 1136.5, with an exact p-value of 0.0008274. It puts Head 1’s median 1.200 g above Head 2’s, between 0.500 and 1.900 g at 95.04% confidence, close to the t test’s 1.04 g.

## 2-sample bootstrap

*by StatLab · Jan 14, 2027, 5:00 AM*

## Note

*by StatLab · Jan 14, 2027, 5:00 AM*

The bootstrap puts an interval on the difference of the medians without ranks or a normal curve. The 2-sample bootstrap (Stat › Resampling › 2-sample bootstrap) draws 30 jars from each head’s own 30, with replacement, 10,000 times, and takes the difference of the medians each time: Head 1’s median, 502.95 g, is 1.200 g above Head 2’s, 501.75 g, and 95% of the resampled differences fall between 0.550 and 2.150 g, all above 0. The seed, 2026, makes the same resamples every time the project runs.

## Randomization test

*by StatLab · Jan 14, 2027, 5:00 AM*

## Note

*by StatLab · Jan 14, 2027, 5:00 AM*

If the heads filled alike, which jar came from which head would not matter. The randomization test (Stat › Resampling › Randomization test) shuffles the 60 jars between the heads 10,000 times: only 30 shuffles parted the means by as much as the 1.040 g the heads show, p = 0.003, with a standard error of 0.00055 from the shuffling. The same verdict as the 2-sample t test, with no assumption about the shape of the weights.

## 1 variance

*by StatLab · Jan 14, 2027, 5:00 AM*

## Note

*by StatLab · Jan 14, 2027, 5:00 AM*

Is each head’s spread within the filler’s 1.5 g? The 1 variance test (Stat › Basic Statistics › 1 variance) tests each head’s standard deviation against it, by Bonett’s method, which does not need normal data, and by the chi-square test, which does. Head 1, at 1.2620 g, gives p = 0.444 by Bonett’s method and 0.249 by chi-square; Head 2, at 1.3778 g, 0.590 and 0.589. Neither head’s spread differs from the filler’s record. Head 1’s Bonett interval, 0.8524 to 1.9992 g, is wider than its chi-square one, 1.0051 to 1.6966 g: Bonett’s method allows for the long tail its light jar gives, where the chi-square test assumes normal data.

## 1-sample bootstrap

*by StatLab · Jan 14, 2027, 5:00 AM*

## Note

*by StatLab · Jan 14, 2027, 5:00 AM*

The 1-sample bootstrap (Stat › Resampling › 1-sample bootstrap) gives each head’s standard deviation an interval without assuming normal data, from 10,000 resamples of its 30 jars: Head 1’s 1.2620 g lies between 0.7681 and 1.6617 g, Head 2’s 1.3778 g between 0.9866 and 1.6900 g. Both hold the filler’s 1.5 g, as the tests above found.

## 1 variance

*by StatLab · Jan 14, 2027, 5:00 AM*

## Note

*by StatLab · Jan 14, 2027, 5:00 AM*

Would 30 jars notice a head whose spread had grown? Power and sample size for 1 variance (Stat › Power and Sample Size › 1 variance), for the chi-square test that the standard deviation is above the filler’s, gives power 0.558949 if it were 1.25 times the filler’s and 0.923468 if 1.5 times: a large growth would show, a modest one only about half the time.

## 2 variances

*by StatLab · Jan 14, 2027, 5:00 AM*

## Note

*by StatLab · Jan 14, 2027, 5:00 AM*

Do the heads vary alike? The 2 variances test (Stat › Basic Statistics › 2 variances) puts the ratio of their standard deviations at 0.915966, and neither Bonett’s test (p = 0.713) nor Levene’s (p = 0.422) finds a difference. Welch’s t test above did not need equal spreads, and the heads have them anyway: moving Head 1’s mean is the whole fix.

## 2 variances

*by StatLab · Jan 14, 2027, 5:00 AM*

## Note

*by StatLab · Jan 14, 2027, 5:00 AM*

How different must the heads’ spreads be for 30 jars each to show it? Power and sample size for 2 variances (Stat › Power and Sample Size › 2 variances), for Levene’s test with power 0.8, finds the ratios of standard deviations it detects: below 0.552012 or above 1.81155. The heads’ ratio, 0.915966, is far inside that range, so the test above could not have told a ratio this close to 1 from equal spreads either way.

## Sample size for tolerance intervals

*by StatLab · Jan 14, 2027, 5:00 AM*

## Note

*by StatLab · Jan 14, 2027, 5:00 AM*

To promise customers a range that holds 95% of jars, with 95% confidence, a tolerance interval needs enough jars. Sample size for tolerance intervals (Stat › Power and Sample Size › Sample size for tolerance intervals) shows what 30 and 100 jars a head would give. With 30, a normal interval covers more than 99.776% of jars only 5% of the time, so it is wide; and one without the normal assumption, from the lightest jar to the heaviest, covers 95% with only 44.65% confidence. With 100 jars the normal interval’s 99.776% drops to 98.6914%, and the other reaches 96.29% confidence.

## Tolerance intervals

*by StatLab · Jan 14, 2027, 5:00 AM*

## Note

*by StatLab · Jan 14, 2027, 5:00 AM*

With the 30 jars a head already weighed, a tolerance interval (Stat › Quality Tools › Tolerance intervals) gives the range itself: with 95% confidence, at least 95% of Head 1's jars weigh between 499.572 and 506.021 g, and of Head 2's between 498.236 and 505.277 g. Each is the mean plus or minus 2.55489 standard deviations, wider than the jars' own scatter because 30 jars only estimate it. Without the normal assumption, the lightest to the heaviest of Head 1's jars, 498.8 to 504.8 g, cover 95% with far less confidence, as the sample size study warned.

## Compare with a target, two groups or more

*by StatLab · Jan 14, 2027, 5:00 AM*

## Note

*by StatLab · Jan 14, 2027, 5:00 AM*

Before adjusting a head because of that 2-sample t test, is there anything in the data to doubt it? The Assistant (Assistant › Compare with a target, two groups or more) runs the test and puts a report card beside it, told that 1 g is the smallest difference that would matter and that the jars are in the order they were filled. All six checks are Good: 30 jars a head would notice a true gap of 1 g about 82.2% of the time; the jar furthest out, 498.8 g, is no stranger than luck allows once both heads are looked at (p = 0.0288843, against the card’s cutoff of 0.01); the two heads vary alike, the wider spread 1.09 times the narrower; and in the order of filling nothing drifts, with 1 jar in 60 outside the ordinary limits. The result can be leaned on.

## Note

*by StatLab · Jan 14, 2027, 5:00 AM*

Findings and actions:

1\. Head 1 averages 502.797 g, above the 502 g target and about a gram above Head 2. Action: bring Head 1’s setting down to the target.  
2\. Head 2 shows no offset that 30 jars can detect: its mean is between 501.2199 and 502.2934 g. Action: none for now; weigh more jars if a smaller offset matters.  
3\. Both heads keep the filler’s 1.5 g spread, and each other’s. Action: none.

Next: weigh 30 new jars from Head 1 and paste them over its column; every result in this project runs again on the new data.

*Made with StatLab (statlab.cc), free software provided as is, without warranty. Check important results independently.*

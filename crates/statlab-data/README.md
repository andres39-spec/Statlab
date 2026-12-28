# statlab-data

The worksheet of [StatLab](https://statlab.cc), a free statistics app for quality work: typed columns,
number and date formats in English and Spanish conventions, a formula language with a calculator
(checked against NIST's NumAcc datasets), the Data and Calc operations with undo, CSV and delimited
text with detection of the delimiter, decimal separator, date order and encoding, Excel workbooks
(`.xlsx`, read and written), StatLab's `.statlab` project files and recipes.

It reads and writes numbers and dates exactly as JavaScript does (shortest digits, `toPrecision`,
`toFixed`, `Date.UTC`), so files made in the browser and by the command line agree byte for byte.

The API follows StatLab's needs and will change before 1.0. The Excel reader and writer and the ZIP
code translate read-excel-file, write-excel-file and fflate, and its collation tables come from ICU:
see NOTICE.

License: GNU AGPL version 3 only (AGPL-3.0-only), with the notices in NOTICE (MIT and Unicode-3.0).

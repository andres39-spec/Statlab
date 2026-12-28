# statlab-engine

Every Stat and Graph analysis of [StatLab](https://statlab.cc), a free statistics app for quality
work: descriptive statistics and normality tests, the statistics behind its graphs, the 12 control
charts with the 8 tests for special causes, capability analysis, probability and distribution plots,
and the tests of means, proportions, rates, variances, correlation and outliers.

Each analysis takes its settings and data as JSON and gives its result as JSON, in the shapes StatLab
stores in its project files:

```rust
let input = r#"{"columns": [{"name": "Diameter", "values": [10.02, 9.98, 10.01, null, 10.03]}]}"#;
let output = statlab_engine::run("stat.basic.descriptive", input).unwrap();
assert!(output.contains(r#""N":4"#) && output.contains(r#""N*":1"#));
```

`statlab_engine::COMMANDS` lists the commands. Every number is held to published reference answers
(NIST's certified datasets, textbook examples) and to SciPy and mpmath in the repository's tests.

The API follows StatLab's needs and will change before 1.0. Parts follow code from SciPy, NumPy and
CPython: see NOTICE.

License: GNU AGPL version 3 only (AGPL-3.0-only), with the notices in NOTICE for the code it translates (BSD-3-Clause, PSF-2.0).

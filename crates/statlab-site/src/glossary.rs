//! The bilingual glossary at /learn/glossary/ and /es/aprende/glosario/: each term with its name in
//! English and Spanish, its meaning and the article that explains it. Most definitions are the
//! ones the app's results show (statlab-report's `result_strings`), so the glossary and the app
//! always say the same thing. A translation of v1's `src/site/glossary.ts`.

use statlab_report::i18n::Localized;
use statlab_report::views::result_strings as rs;

pub struct GlossaryEntry {
    pub term: Localized,
    pub text: Localized,
    /// The Learn article that explains the term, by id.
    pub article: &'static str,
    /// Values for the definition's placeholders.
    pub vars: &'static [(&'static str, &'static str)],
}

const fn same(term: &'static str) -> Localized {
    Localized { en: term, es: term }
}

pub const GLOSSARY: &[GlossaryEntry] = &[
    // Basic statistics
    GlossaryEntry { term: same("N"), text: rs::glossaryN, article: "descriptive-statistics", vars: &[] },
    GlossaryEntry { term: same("N*"), text: rs::glossaryNMissing, article: "descriptive-statistics", vars: &[] },
    GlossaryEntry { term: rs::statMean, text: rs::glossaryMean, article: "descriptive-statistics", vars: &[] },
    GlossaryEntry { term: rs::statSEMean, text: rs::glossarySEMean, article: "descriptive-statistics", vars: &[] },
    GlossaryEntry {
        term: Localized { en: "Standard deviation (StDev)", es: "Desviación estándar (Desv. est.)" },
        text: rs::glossaryStDev,
        article: "descriptive-statistics",
        vars: &[],
    },
    GlossaryEntry {
        term: Localized { en: "Quartiles (Q1, median, Q3)", es: "Cuartiles (Q1, mediana, Q3)" },
        text: rs::glossaryQuartiles,
        article: "descriptive-statistics",
        vars: &[],
    },
    GlossaryEntry {
        term: Localized { en: "Minimum and maximum", es: "Mínimo y máximo" },
        text: rs::glossaryExtremes,
        article: "descriptive-statistics",
        vars: &[],
    },
    GlossaryEntry { term: rs::summaryVariance, text: rs::glossaryVariance, article: "graphical-summary", vars: &[] },
    GlossaryEntry { term: rs::summarySkewness, text: rs::glossarySkewness, article: "graphical-summary", vars: &[] },
    GlossaryEntry { term: rs::summaryKurtosis, text: rs::glossaryKurtosis, article: "graphical-summary", vars: &[] },
    GlossaryEntry {
        term: Localized { en: "Confidence interval (CI)", es: "Intervalo de confianza (IC)" },
        text: rs::glossaryCi,
        article: "confidence-intervals-explained",
        vars: &[],
    },
    GlossaryEntry { term: rs::normalityPValue, text: rs::glossaryPValue, article: "normality-test", vars: &[] },
    GlossaryEntry { term: same("Anderson-Darling"), text: rs::glossaryAd, article: "normality-test", vars: &[] },
    GlossaryEntry { term: same("Ryan-Joiner"), text: rs::glossaryRj, article: "normality-test", vars: &[] },
    GlossaryEntry { term: same("Kolmogorov-Smirnov"), text: rs::glossaryKs, article: "normality-test", vars: &[] },
    GlossaryEntry { term: rs::relR, text: rs::relGlossaryR, article: "correlation", vars: &[] },
    GlossaryEntry { term: rs::relRsq, text: rs::relGlossaryRsq, article: "scatterplot", vars: &[] },
    GlossaryEntry { term: same("S"), text: rs::relGlossaryS, article: "scatterplot", vars: &[] },
    GlossaryEntry { term: rs::relGlossaryLineTerm, text: rs::relGlossaryLine, article: "scatterplot", vars: &[] },
    // Graphs
    GlossaryEntry {
        term: Localized { en: "Histogram bar", es: "Barra del histograma" },
        text: rs::glossaryBar,
        article: "histogram",
        vars: &[],
    },
    GlossaryEntry { term: rs::glossaryNormalCurveTerm, text: rs::glossaryNormalCurve, article: "histogram", vars: &[] },
    GlossaryEntry { term: rs::glossaryBoxTerm, text: rs::glossaryBox, article: "boxplot", vars: &[] },
    GlossaryEntry { term: rs::glossaryWhiskerTerm, text: rs::glossaryWhisker, article: "boxplot", vars: &[] },
    GlossaryEntry { term: rs::glossaryOutlierTerm, text: rs::glossaryOutlier, article: "boxplot", vars: &[] },
    GlossaryEntry { term: rs::glossaryIndividualValueTerm, text: rs::glossaryIndividualValue, article: "individual-value-plot", vars: &[] },
    GlossaryEntry { term: rs::glossaryTimeSeriesTerm, text: rs::glossaryTimeSeries, article: "time-series-plot", vars: &[] },
    GlossaryEntry { term: rs::dotGlossaryTerm, text: rs::dotGlossary, article: "dotplot", vars: &[] },
    GlossaryEntry { term: rs::dotGlossaryWidthTerm, text: rs::dotGlossaryWidth, article: "dotplot", vars: &[] },
    GlossaryEntry { term: rs::ipGlossarySeTerm, text: rs::ipGlossarySe, article: "interval-plot", vars: &[] },
    GlossaryEntry { term: rs::ipPooledStDev, text: rs::ipGlossaryPooled, article: "interval-plot", vars: &[] },
    GlossaryEntry {
        term: Localized { en: "Panel (matrix plot)", es: "Panel (gráfica de matriz)" },
        text: rs::matrixGlossary,
        article: "matrix-plot",
        vars: &[],
    },
    GlossaryEntry { term: rs::bubbleGlossaryTerm, text: rs::bubbleGlossary, article: "bubble-plot", vars: &[] },
    GlossaryEntry { term: rs::bcGlossaryTerm, text: rs::bcGlossary, article: "bar-chart", vars: &[] },
    GlossaryEntry { term: rs::bcGlossaryClusterTerm, text: rs::bcGlossaryCluster, article: "bar-chart", vars: &[] },
    GlossaryEntry { term: rs::bcGlossaryStackTerm, text: rs::bcGlossaryStack, article: "bar-chart", vars: &[] },
    GlossaryEntry { term: rs::bcGlossaryWithinTerm, text: rs::bcGlossaryWithin, article: "bar-chart", vars: &[] },
    GlossaryEntry { term: rs::pcGlossaryTerm, text: rs::pcGlossary, article: "pie-chart", vars: &[] },
    GlossaryEntry {
        term: Localized { en: "Other (slice or bar)", es: "Otros (rebanada o barra)" },
        text: rs::pcGlossaryOther,
        article: "pie-chart",
        vars: &[("max", "7")],
    },
    GlossaryEntry { term: rs::dpDensity, text: rs::dpGlossaryDensity, article: "distribution-plot", vars: &[] },
    GlossaryEntry { term: rs::dpProbability, text: rs::dpGlossaryProbability, article: "distribution-plot", vars: &[] },
    GlossaryEntry { term: rs::dpTail, text: rs::dpGlossaryTail, article: "distribution-plot", vars: &[] },
    GlossaryEntry { term: rs::ppPercentile, text: rs::ppGlossaryPercentile, article: "probability-plot", vars: &[] },
    GlossaryEntry { term: rs::ppPlottingPosition, text: rs::ppGlossaryPosition, article: "probability-plot", vars: &[] },
    // Control charts
    GlossaryEntry { term: rs::ccGlossaryCenterTerm, text: rs::ccGlossaryCenter, article: "control-charts-explained", vars: &[] },
    GlossaryEntry { term: rs::ccGlossaryLimitsTerm, text: rs::ccGlossaryLimits, article: "control-charts-explained", vars: &[] },
    GlossaryEntry { term: rs::ccGlossarySpecialTerm, text: rs::ccGlossarySpecial, article: "common-vs-special-cause-variation", vars: &[] },
    GlossaryEntry { term: rs::ccGlossaryTestsTerm, text: rs::ccGlossaryTests, article: "special-cause-tests", vars: &[] },
    GlossaryEntry { term: rs::ccGlossarySubgroupTerm, text: rs::ccGlossarySubgroup, article: "control-charts-explained", vars: &[] },
    GlossaryEntry { term: rs::ccSigmaWithin, text: rs::ccGlossarySigma, article: "control-charts-explained", vars: &[] },
    GlossaryEntry { term: rs::ccStage, text: rs::ccGlossaryStage, article: "control-charts-explained", vars: &[] },
    GlossaryEntry { term: rs::ccYMR, text: rs::ccGlossaryMovingRange, article: "i-mr-chart", vars: &[] },
    // Capability
    GlossaryEntry { term: same("Cp"), text: rs::capGlossaryCp, article: "cp-cpk-pp-ppk", vars: &[] },
    GlossaryEntry { term: same("Cpk"), text: rs::capGlossaryCpk, article: "cp-cpk-pp-ppk", vars: &[] },
    GlossaryEntry { term: Localized { en: "Pp and Ppk", es: "Pp y Ppk" }, text: rs::capGlossaryPp, article: "cp-cpk-pp-ppk", vars: &[] },
    GlossaryEntry { term: same("Cpm"), text: rs::capGlossaryCpm, article: "cp-cpk-pp-ppk", vars: &[] },
    GlossaryEntry { term: same("PPM"), text: rs::capGlossaryPpm, article: "capability-analysis-normal", vars: &[] },
    GlossaryEntry { term: rs::capStDevOverall, text: rs::capGlossaryOverall, article: "cp-cpk-pp-ppk", vars: &[] },
    GlossaryEntry { term: rs::capZBench, text: rs::capGlossaryZ, article: "capability-analysis-normal", vars: &[] },
    // Quality tools
    GlossaryEntry { term: rs::rcGlossaryAboutTerm, text: rs::rcGlossaryAbout, article: "run-chart", vars: &[] },
    GlossaryEntry { term: rs::rcGlossaryUpDownTerm, text: rs::rcGlossaryUpDown, article: "run-chart", vars: &[] },
    GlossaryEntry { term: rs::rcGlossaryClusteringTerm, text: rs::rcGlossaryClustering, article: "run-chart", vars: &[] },
    GlossaryEntry { term: rs::rcGlossaryTrendsTerm, text: rs::rcGlossaryTrends, article: "run-chart", vars: &[] },
    GlossaryEntry { term: rs::paGlossaryParetoTerm, text: rs::paGlossaryPareto, article: "pareto-chart", vars: &[] },
    GlossaryEntry { term: rs::paCumulativeTitle, text: rs::paGlossaryCumulative, article: "pareto-chart", vars: &[] },
    GlossaryEntry {
        term: Localized { en: "Effect (cause-and-effect diagram)", es: "Efecto (diagrama de causa y efecto)" },
        text: rs::ceGlossaryEffect,
        article: "cause-and-effect-diagram",
        vars: &[],
    },
    GlossaryEntry {
        term: Localized { en: "Branch (cause-and-effect diagram)", es: "Rama (diagrama de causa y efecto)" },
        text: rs::ceGlossaryBranch,
        article: "cause-and-effect-diagram",
        vars: &[],
    },
    GlossaryEntry { term: rs::ckGlossaryChunkyTerm, text: rs::ckGlossaryChunky, article: "chunky-data-check", vars: &[] },
    GlossaryEntry { term: rs::ckGlossaryIncrementTerm, text: rs::ckGlossaryIncrement, article: "chunky-data-check", vars: &[] },
    GlossaryEntry { term: rs::ckGlossaryValuesTerm, text: rs::ckGlossaryValues, article: "chunky-data-check", vars: &[] },
];

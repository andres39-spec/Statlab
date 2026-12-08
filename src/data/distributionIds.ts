// The distributions' names alone, light enough for the project-file checks that load with the app;
// ./distributionCatalog.ts has everything else about them.
export const DISTRIBUTION_IDS = [
  'normal',
  'lognormal',
  'exponential',
  'weibull',
  'gamma',
  'beta',
  'uniform',
  't',
  'chisquare',
  'f',
  'binomial',
  'poisson',
  'integer',
] as const
export type DistributionId = (typeof DISTRIBUTION_IDS)[number]

export const isDistributionId = (value: unknown): value is DistributionId => DISTRIBUTION_IDS.includes(value as DistributionId)

/** How many parameters each distribution takes (`params` in ./distributionCatalog.ts, which a test keeps in step). */
export const PARAMETER_COUNTS: Record<DistributionId, number> = {
  normal: 2,
  lognormal: 3,
  exponential: 2,
  weibull: 3,
  gamma: 3,
  beta: 2,
  uniform: 2,
  t: 1,
  chisquare: 1,
  f: 2,
  binomial: 2,
  poisson: 1,
  integer: 2,
}

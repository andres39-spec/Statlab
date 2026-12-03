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

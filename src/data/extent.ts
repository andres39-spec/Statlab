// The largest and smallest of many numbers. Math.max(...values) passes every value as an argument,
// which overflows the call stack past roughly 100,000 values (fewer in some browsers), so long
// columns and files take these folds instead. Each gives what Math.max or Math.min would, NaN and
// -0 included; with no values, `start`.

export function largest(values: Iterable<number>, start = Number.NEGATIVE_INFINITY): number {
  let result = start
  for (const value of values) result = Math.max(result, value)
  return result
}

export function smallest(values: Iterable<number>, start = Number.POSITIVE_INFINITY): number {
  let result = start
  for (const value of values) result = Math.min(result, value)
  return result
}

// What the report builder remembers, saved with the project so a coworker gets the same report.

export type Paper = 'auto' | 'letter' | 'a4'
export const PAPERS: readonly Paper[] = ['auto', 'letter', 'a4']

export interface ReportSettings {
  /** Report items whose check box differs from its default, by item key. */
  toggled: string[]
  /** Page size of the PDF; auto follows the browser's region (Letter in the Americas, A4 elsewhere). */
  paper: Paper
}

export const DEFAULT_REPORT: ReportSettings = { toggled: [], paper: 'auto' }

const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null

export function readReportSettings(data: unknown): ReportSettings {
  if (!isRecord(data)) return DEFAULT_REPORT
  const toggled = Array.isArray(data.toggled)
    ? [...new Set(data.toggled.filter((key): key is string => typeof key === 'string' && key.length <= 200))].slice(0, 10_000)
    : []
  const paper = PAPERS.includes(data.paper as Paper) ? (data.paper as Paper) : 'auto'
  return { toggled, paper }
}

/** Regions that use US Letter paper; the rest of the world uses A4. */
const LETTER_REGIONS = new Set(['US', 'CA', 'MX', 'PH', 'CL', 'CO', 'VE', 'CR', 'GT', 'PR', 'PA', 'SV', 'DO', 'NI', 'HN', 'BO'])

/** The page size for a setting: auto follows the first browser language that names a region. */
export function resolvePaper(paper: Paper, languages: readonly string[]): 'letter' | 'a4' {
  if (paper !== 'auto') return paper
  for (const language of languages) {
    const region = language.split(/[-_]/)[1]
    if (region && /^[A-Za-z]{2}$/.test(region)) return LETTER_REGIONS.has(region.toUpperCase()) ? 'letter' : 'a4'
  }
  return languages[0]?.toLowerCase().startsWith('en') ? 'letter' : 'a4'
}

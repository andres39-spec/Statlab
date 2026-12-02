/** Order of day, month and year in a numeric date such as 02/12/2026. */
export type DateOrder = 'dmy' | 'mdy' | 'ymd'

/**
 * How the user's region writes numbers and dates. It follows the browser's locale,
 * not the interface language: an engineer in Spain reads the English interface
 * but still types 10,25.
 */
export interface Regional {
  decimal: '.' | ','
  dateOrder: DateOrder
}

export const DEFAULT_REGIONAL: Regional = { decimal: '.', dateOrder: 'mdy' }

export function regionalFor(locale: string): Regional {
  try {
    const decimalPart = new Intl.NumberFormat(locale).formatToParts(1.5).find((part) => part.type === 'decimal')
    const order = new Intl.DateTimeFormat(locale, {
      year: 'numeric',
      month: '2-digit',
      day: '2-digit',
      timeZone: 'UTC',
    })
      .formatToParts(new Date(Date.UTC(2026, 10, 30)))
      .filter((part) => part.type === 'day' || part.type === 'month' || part.type === 'year')
      .map((part) => part.type[0])
      .join('')
    return {
      decimal: decimalPart?.value === ',' ? ',' : '.',
      dateOrder: order === 'dmy' || order === 'mdy' || order === 'ymd' ? order : DEFAULT_REGIONAL.dateOrder,
    }
  } catch {
    // Invalid locale tag.
    return DEFAULT_REGIONAL
  }
}

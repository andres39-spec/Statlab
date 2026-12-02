import { parseDelimited, toDelimited } from './delimited'

/** Tab-separated text, the format spreadsheets put on the clipboard. */
export const parseTsv = (text: string): string[][] => parseDelimited(text, '\t')

export const toTsv = (rows: readonly (readonly string[])[]): string => toDelimited(rows, '\t')

import { createContext } from 'react'

/** Where to learn about the tool a dialog belongs to: its Learn article and its formulas. The dialog's host provides it. */
export interface DialogHelp {
  learn?: { path: string; title: string }
  formulas?: string
}

export const DialogHelpContext = createContext<DialogHelp>({})

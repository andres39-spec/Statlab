import { useLayoutEffect, useRef } from 'react'
import type { CalcPad } from '../app/shell'
import { useMounted } from '../app/useMounted'
import type { Regional } from '../data/regional'
import type { Worksheet } from '../data/worksheet'
import { useI18n } from '../i18n/context'

interface SuperCalculatorProps {
  worksheet: Worksheet
  regional: Regional
  /** Changes each time the calculator is asked for again (Ctrl+K), to bring focus back to its input. */
  focusRequest: number
  onClose: () => void
  /** Open the user guide at a section. */
  onOpenGuide: (section: string) => void
}

/**
 * Calc › Super calculator: a panel beside the worksheet for quick answers. Since R10 it is the Rust
 * shell's (crates/statlab-web/src/ui/super_calc.rs); the page keeps the worksheet until R10 moves
 * its state into Rust.
 */
export function SuperCalculator(props: SuperCalculatorProps) {
  const { shell } = useI18n()
  const latest = useRef(props)
  useLayoutEffect(() => {
    latest.current = props
  })
  const pad = useRef<CalcPad | null>(null)
  const host = useMounted((parent) => {
    const mounted = shell.mountCalculator(parent, latest.current.worksheet, latest.current.regional, {
      close: () => latest.current.onClose(),
      openGuide: (section: string) => latest.current.onOpenGuide(section),
    })
    pad.current = mounted
    return {
      unmount: () => {
        pad.current = null
        mounted.unmount()
        mounted.free()
      },
    }
  })
  const { worksheet, regional, focusRequest } = props
  const first = useRef(true)
  useLayoutEffect(() => {
    if (first.current) first.current = false
    else pad.current?.setWorksheet(worksheet)
  }, [worksheet])
  useLayoutEffect(() => pad.current?.setRegional(regional), [regional])
  useLayoutEffect(() => pad.current?.focus(), [focusRequest])

  return <div className="shell-part" ref={host} />
}

import { useSyncExternalStore } from 'react'
import type { Engine, EngineState } from './engine'

/** The engine's state, re-rendering when it changes. */
export function useEngineState(engine: Engine): EngineState {
  return useSyncExternalStore(engine.subscribe, () => engine.state)
}

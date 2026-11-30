/**
 * Lab 22-02 — Feature flags
 *
 * Runtime overrides over safe defaults. `whenEnabled` gates side effects.
 */

export function createFlagStore(initial: Record<string, boolean> = {}) {
  const overrides = new Map<string, boolean>(Object.entries(initial))

  return {
    set(name: string, enabled: boolean) {
      overrides.set(name, enabled)
    },
    clear(name: string) {
      overrides.delete(name)
    },
    isEnabled(name: string, defaultValue: boolean): boolean {
      return overrides.has(name) ? (overrides.get(name) as boolean) : defaultValue
    },
    whenEnabled<T>(name: string, defaultValue: boolean, fn: () => T): T | undefined {
      if (!this.isEnabled(name, defaultValue)) return undefined
      return fn()
    }
  }
}

export type FlagStore = ReturnType<typeof createFlagStore>

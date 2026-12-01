/**
 * Lab 16-04 — Electron multi-compile graph (main / preload / renderer)
 *
 * Model three bundles with different allowed APIs.
 */

export type Graph = 'main' | 'preload' | 'renderer'

export type ModuleUse = {
  id: string
  graph: Graph
  /** APIs this module touches */
  apis: Array<'fs' | 'path' | 'document' | 'window' | 'contextBridge' | 'ipcRenderer' | 'BrowserWindow'>
}

const ALLOWED: Record<Graph, Set<ModuleUse['apis'][number]>> = {
  main: new Set(['fs', 'path', 'BrowserWindow']),
  preload: new Set(['contextBridge', 'ipcRenderer']),
  renderer: new Set(['document', 'window'])
}

/** Return API names that are illegal for the module's graph */
export function illegalApis(mod: ModuleUse): string[] {
  const allowed = ALLOWED[mod.graph]
  return mod.apis.filter((api) => !allowed.has(api))
}

export type BridgeSpec = {
  /** preload exposes these method names on window.api */
  methods: string[]
}

/**
 * Validate a privileged split:
 * - main may use BrowserWindow/fs
 * - renderer must NOT use fs / BrowserWindow / contextBridge
 * - every bridge method name must be non-empty and unique
 * Return list of human-readable violations (empty = ok).
 */
export function auditElectronSplit(modules: ModuleUse[], bridge: BridgeSpec): string[] {
  const violations: string[] = []

  for (const mod of modules) {
    for (const api of illegalApis(mod)) {
      violations.push(`${mod.id} (${mod.graph}) must not use ${api}`)
    }
  }

  // Bridge methods must be non-empty and unique — duplicate IPC names are footguns.
  const seen = new Set<string>()
  for (const name of bridge.methods) {
    if (!name) {
      violations.push('bridge method name is empty')
      continue
    }
    if (seen.has(name)) {
      violations.push(`duplicate bridge method: ${name}`)
    } else {
      seen.add(name)
    }
  }

  return violations
}

export { ALLOWED }

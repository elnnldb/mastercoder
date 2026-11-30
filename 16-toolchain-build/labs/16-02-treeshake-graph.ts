/**
 * Lab 16-02 — tree-shake reachability
 *
 * Given modules with static import edges and sideEffects flags,
 * compute which modules must be included from entry.
 *
 * Rules:
 * - walk imports from entry
 * - if a module has sideEffects:true, include it even if only imported for side effects
 * - if sideEffects:false, only include if reachable AND (it's entry or its exports are used)
 *
 * Simplified model: import means "uses exports". Include all reachable modules.
 * Additionally include any sideEffects:true module that is imported (same as reachable).
 * Dead modules = not reachable from entry.
 */

export type ModuleInfo = {
  id: string
  imports: string[]
  sideEffects: boolean
}

export function reachable(entry: string, modules: ModuleInfo[]): Set<string> {
  const byId = new Map(modules.map((m) => [m.id, m]))
  const seen = new Set<string>()
  const queue = [entry]
  // BFS from entry; ignore unknown import ids.
  while (queue.length) {
    const id = queue.pop()!
    if (seen.has(id)) continue
    const mod = byId.get(id)
    if (!mod) continue
    seen.add(id)
    for (const dep of mod.imports) queue.push(dep)
  }
  return seen
}

export function deadCode(entry: string, modules: ModuleInfo[]): string[] {
  const live = reachable(entry, modules)
  // Sorted ids that the bundler can drop.
  return modules.map((m) => m.id).filter((id) => !live.has(id)).sort()
}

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
  // TODO: BFS/DFS from entry following imports; unknown import ids ignored
  throw new Error('TODO: reachable')
}

export function deadCode(entry: string, modules: ModuleInfo[]): string[] {
  // TODO: module ids not in reachable, sorted
  throw new Error('TODO: deadCode')
}

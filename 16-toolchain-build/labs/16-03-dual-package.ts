/**
 * Lab 16-03 — package exports resolution (Node-ish)
 */

export type Pkg = {
  name: string
  main?: string
  module?: string
  types?: string
  exports?: Record<
    string,
    string | { import?: string; require?: string; types?: string; default?: string }
  >
  type?: 'module' | 'commonjs'
}

export type ResolveCond = 'import' | 'require'

/**
 * Resolve subpath (e.g. '.' or './utils') under conditions.
 * Prefer exports map; fallback to main/module.
 * Return null if unresolved.
 */
export function resolveExport(
  pkg: Pkg,
  subpath: string,
  condition: ResolveCond
): string | null {
  if (pkg.exports) {
    const entry = pkg.exports[subpath]
    if (entry == null) return null
    if (typeof entry === 'string') return entry
    // Condition match, then default.
    if (condition === 'import' && entry.import) return entry.import
    if (condition === 'require' && entry.require) return entry.require
    if (entry.default) return entry.default
    return null
  }
  // Fallback only for package root.
  if (subpath !== '.') return null
  if (condition === 'import' && pkg.module) return pkg.module
  if (pkg.main) return pkg.main
  if (pkg.module) return pkg.module
  return null
}

/**
 * Dual package hazard detector:
 * true if both CJS and ESM entry exist and could load two copies
 * (exports['.'] has both import and require pointing to different files)
 */
export function hasDualPackageHazard(pkg: Pkg): boolean {
  const root = pkg.exports?.['.']
  if (!root || typeof root === 'string') return false
  // Same file for both conditions = one module instance.
  return Boolean(root.import && root.require && root.import !== root.require)
}

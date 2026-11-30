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
  // TODO
  throw new Error('TODO: resolveExport')
}

/**
 * Dual package hazard detector:
 * true if both CJS and ESM entry exist and could load two copies
 * (exports['.'] has both import and require pointing to different files)
 */
export function hasDualPackageHazard(pkg: Pkg): boolean {
  // TODO
  throw new Error('TODO: hasDualPackageHazard')
}

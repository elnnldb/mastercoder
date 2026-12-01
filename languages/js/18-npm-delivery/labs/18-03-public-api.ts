/**
 * Lab 18-03 — public API surface control
 *
 * Libraries accidentally export internals. Compute the public names
 * from an index barrel and forbidden deep paths.
 */

export type ExportMap = Record<string, string> // public path -> file

/**
 * Given index exports (named), return sorted public API names.
 * Drop names starting with '_' (internal by convention).
 */
export function publicNames(exported: string[]): string[] {
  return exported.filter((n) => !n.startsWith('_')).sort()
}

/**
 * Consumers sometimes import 'lib/dist/internal/foo'.
 * Allow only paths in exportMap keys (and '.').
 * subpath like './internal/x' → blocked unless in map.
 */
export function isAllowedSubpath(exportMap: ExportMap, subpath: string): boolean {
  // Normalize empty / bare root to '.'
  let key = subpath === '' || subpath === '.' ? '.' : subpath
  if (key !== '.' && !key.startsWith('./')) key = `./${key}`
  return Object.prototype.hasOwnProperty.call(exportMap, key)
}

/**
 * Create export map locking public files only.
 * entries: [['.', 'dist/index.js'], ['./result', 'dist/result.js']]
 */
export function lockExports(entries: Array<[string, string]>): ExportMap {
  const map: ExportMap = {}
  for (const [path, file] of entries) map[path] = file
  return map
}

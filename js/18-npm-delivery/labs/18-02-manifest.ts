/**
 * Lab 18-02 — build a publishable package.json (as object)
 */

export type ManifestInput = {
  name: string
  version: string
  description: string
  /** ESM entry relative path */
  importEntry: string
  /** CJS entry optional */
  requireEntry?: string
  typesEntry: string
  peerReact?: string // e.g. '>=18'
  sideEffects?: boolean
}

/**
 * Produce a package.json-like object with:
 * - type: 'module'
 * - exports['.'] with import/types and require if provided
 * - files: ['dist']
 * - peerDependencies.react if peerReact set
 * - sideEffects default false
 * - license MIT
 */
export function buildManifest(input: ManifestInput): Record<string, unknown> {
  const exportEntry: Record<string, string> = {
    types: input.typesEntry,
    import: input.importEntry
  }
  if (input.requireEntry) exportEntry.require = input.requireEntry

  const pkg: Record<string, unknown> = {
    name: input.name,
    version: input.version,
    description: input.description,
    type: 'module',
    exports: { '.': exportEntry },
    files: ['dist'],
    sideEffects: input.sideEffects ?? false,
    license: 'MIT'
  }
  if (input.peerReact) {
    pkg.peerDependencies = { react: input.peerReact }
  }
  return pkg
}

/**
 * Validate before publish:
 * - name present, version semver-ish X.Y.Z
 * - exports or main present
 * - no secrets keys like 'dotenv' content — flag if dependencies contain exact name 'aws-sdk'
 *   and scripts contain 'prepublishOnly' missing when require publish script? keep simple:
 * Return string[] of problems; empty if ok.
 */
export function validateForPublish(pkg: Record<string, unknown>): string[] {
  const problems: string[] = []
  if (!pkg.name) problems.push('missing name')
  if (typeof pkg.version !== 'string' || !/^\d+\.\d+\.\d+$/.test(pkg.version)) {
    problems.push('invalid version')
  }
  if (!pkg.exports && !pkg.main) problems.push('missing exports or main')
  return problems
}

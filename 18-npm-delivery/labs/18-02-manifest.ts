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
  // TODO
  throw new Error('TODO: buildManifest')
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
  // TODO: problems if !name, !version match /^\d+\.\d+\.\d+$/, !exports && !main
  throw new Error('TODO: validateForPublish')
}

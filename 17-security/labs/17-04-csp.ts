/**
 * Lab 17-04 — Content-Security-Policy builder (defensive)
 */

export type CspDirectives = {
  'default-src'?: string[]
  'script-src'?: string[]
  'style-src'?: string[]
  'img-src'?: string[]
  'connect-src'?: string[]
  'frame-ancestors'?: string[]
  'object-src'?: string[]
  'base-uri'?: string[]
}

/** Serialize directives to a CSP header value (sorted directive names). */
export function buildCsp(directives: CspDirectives): string {
  // TODO: `directive value1 value2; other ...`
  throw new Error('TODO: buildCsp')
}

/**
 * Audit a CSP string for weak/dangerous practices.
 * Flag if:
 * - script-src contains 'unsafe-inline' or 'unsafe-eval' or *
 * - object-src is missing (recommend 'none')
 * - frame-ancestors is missing (clickjacking)
 * Return list of issue strings; empty if reasonably strict.
 */
export function auditCsp(header: string): string[] {
  // TODO
  throw new Error('TODO: auditCsp')
}

/** Opinionated secure baseline for a static SPA shell */
export function secureSpaCsp(opts?: { apiOrigin?: string }): string {
  // TODO: default-src 'self'; script-src 'self'; style-src 'self';
  // img-src 'self' data:; object-src 'none'; base-uri 'self'; frame-ancestors 'none'
  // connect-src 'self' + apiOrigin if provided
  throw new Error('TODO: secureSpaCsp')
}

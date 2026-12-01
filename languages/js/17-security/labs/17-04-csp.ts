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
  // Sorted names keep headers deterministic for tests and diffs.
  const names = Object.keys(directives).sort() as Array<keyof CspDirectives>
  return names
    .map((name) => {
      const values = directives[name] ?? []
      return `${name} ${values.join(' ')}`
    })
    .join('; ')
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
  const issues: string[] = []
  const parts = header.split(';').map((p) => p.trim()).filter(Boolean)
  const map = new Map<string, string[]>()
  for (const part of parts) {
    const [name, ...rest] = part.split(/\s+/)
    if (name) map.set(name, rest)
  }

  const script = map.get('script-src') ?? []
  if (script.includes("'unsafe-inline'")) issues.push("script-src allows 'unsafe-inline'")
  if (script.includes("'unsafe-eval'")) issues.push("script-src allows 'unsafe-eval'")
  if (script.includes('*')) issues.push('script-src allows *')

  if (!map.has('object-src')) issues.push("missing object-src (recommend 'none')")
  if (!map.has('frame-ancestors')) issues.push('missing frame-ancestors (clickjacking)')

  return issues
}

/** Opinionated secure baseline for a static SPA shell */
export function secureSpaCsp(opts?: { apiOrigin?: string }): string {
  const connect: string[] = ["'self'"]
  if (opts?.apiOrigin) connect.push(opts.apiOrigin)

  return buildCsp({
    'default-src': ["'self'"],
    'script-src': ["'self'"],
    'style-src': ["'self'"],
    'img-src': ["'self'", 'data:'],
    'object-src': ["'none'"],
    'base-uri': ["'self'"],
    'frame-ancestors': ["'none'"],
    'connect-src': connect
  })
}

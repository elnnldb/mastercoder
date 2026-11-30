/**
 * Lab 17-01 — safe URLs / hrefs (XSS & javascript: defense)
 */

/**
 * Allow only http: and https: URLs.
 * Reject javascript:, data:, vbscript:, empty, and relative if allowRelative=false.
 * Trim input. Return normalized href string or null.
 */
export function safeHref(input: string, opts?: { allowRelative?: boolean }): string | null {
  const raw = input.trim()
  if (!raw) return null

  // Relative paths (no scheme) — only when explicitly allowed.
  if (raw.startsWith('/') && !raw.startsWith('//')) {
    return opts?.allowRelative ? raw : null
  }

  // Scheme check before URL parsing — blocks javascript:/data: even with weird casing.
  const schemeMatch = /^([a-z][a-z0-9+.-]*):/i.exec(raw)
  if (schemeMatch) {
    const scheme = schemeMatch[1]!.toLowerCase()
    if (scheme !== 'http' && scheme !== 'https') return null
  } else {
    // No scheme and not an absolute-path relative → reject.
    return null
  }

  try {
    const u = new URL(raw)
    if (u.protocol !== 'http:' && u.protocol !== 'https:') return null
    // Return trimmed input (not URL.href) so hosts keep no forced trailing slash.
    return raw
  } catch {
    return null
  }
}

/**
 * For React: return props for <a> — href only if safe, else '#' and aria-disabled.
 */
export function safeLinkProps(input: string): { href: string; 'aria-disabled'?: boolean } {
  const href = safeHref(input)
  if (href) return { href }
  return { href: '#', 'aria-disabled': true }
}

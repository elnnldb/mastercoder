/**
 * Lab 17-01 — safe URLs / hrefs (XSS & javascript: defense)
 */

/**
 * Allow only http: and https: URLs.
 * Reject javascript:, data:, vbscript:, empty, and relative if allowRelative=false.
 * Trim input. Return normalized href string or null.
 */
export function safeHref(input: string, opts?: { allowRelative?: boolean }): string | null {
  // TODO
  throw new Error('TODO: safeHref')
}

/**
 * For React: return props for <a> — href only if safe, else '#' and aria-disabled.
 */
export function safeLinkProps(input: string): { href: string; 'aria-disabled'?: boolean } {
  // TODO
  throw new Error('TODO: safeLinkProps')
}

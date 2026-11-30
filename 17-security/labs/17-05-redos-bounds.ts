/**
 * Lab 17-05 — ReDoS defense (bounds, not clever regex)
 *
 * Never "fix" ReDoS by writing a more complex regex. Cap input size and
 * prefer simple scans.
 */

/** Reject if length > maxLen */
export function assertBounded(input: string, maxLen: number): void {
  if (input.length > maxLen) throw new Error('too long')
}

/**
 * Safe email-ish check WITHOUT backtracking traps:
 * - assertBounded(input, 254)
 * - must contain exactly one @
 * - local and domain non-empty
 * - domain contains a dot
 * - only allow [A-Za-z0-9._%+-] local and [A-Za-z0-9.-] domain (simple loops / char tests)
 * Do NOT use nested quantifiers like (a+)+$
 */
export function looksLikeEmail(input: string): boolean {
  try {
    assertBounded(input, 254)
  } catch {
    return false
  }

  // Exactly one @ — avoid regex backtracking entirely.
  const at = input.indexOf('@')
  if (at < 0 || input.indexOf('@', at + 1) !== -1) return false

  const local = input.slice(0, at)
  const domain = input.slice(at + 1)
  if (!local || !domain) return false
  if (!domain.includes('.')) return false

  const localOk = (c: string) => /[A-Za-z0-9._%+-]/.test(c)
  const domainOk = (c: string) => /[A-Za-z0-9.-]/.test(c)
  for (const c of local) if (!localOk(c)) return false
  for (const c of domain) if (!domainOk(c)) return false
  return true
}

/**
 * True if pattern string looks dangerous for user-controlled regex:
 * - contains "+)" or "*)" nested quantifier smell OR
 * - length > 64
 */
export function isDangerousUserRegex(pattern: string): boolean {
  if (pattern.length > 64) return true
  // Nested quantifier smells like (a+)+ or (a*)+
  return pattern.includes('+)') || pattern.includes('*)')
}

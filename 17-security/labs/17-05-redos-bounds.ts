/**
 * Lab 17-05 — ReDoS defense (bounds, not clever regex)
 *
 * Never "fix" ReDoS by writing a more complex regex. Cap input size and
 * prefer simple scans.
 */

/** Reject if length > maxLen */
export function assertBounded(input: string, maxLen: number): void {
  // TODO: throw Error('too long') when over cap
  throw new Error('TODO: 17-05 assertBounded')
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
  // TODO
  throw new Error('TODO: 17-05 looksLikeEmail')
}

/**
 * True if pattern string looks dangerous for user-controlled regex:
 * - contains "+)" or "*)" nested quantifier smell OR
 * - length > 64
 */
export function isDangerousUserRegex(pattern: string): boolean {
  // TODO
  throw new Error('TODO: 17-05 isDangerousUserRegex')
}

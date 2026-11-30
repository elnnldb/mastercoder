/**
 * Lab 15-06 — HTTP cache / conditional requests (production network)
 */

export type CacheEntry = {
  body: string
  etag?: string
  /** epoch ms when stored */
  storedAt: number
  /** Cache-Control max-age seconds */
  maxAgeSec: number
}

export type Incoming = {
  method: 'GET'
  url: string
  headers: Record<string, string>
}

export type CacheDecision =
  | { action: 'miss' }
  | { action: 'hit'; body: string }
  | { action: 'revalidate'; ifNoneMatch: string }

/**
 * Decide using stored entry + nowMs.
 * - no entry → miss
 * - fresh (storedAt + maxAgeSec*1000 > now) → hit
 * - stale but has etag → revalidate with If-None-Match
 * - stale without etag → miss
 */
export function decideGet(
  entry: CacheEntry | undefined,
  nowMs: number
): CacheDecision {
  // TODO
  throw new Error('TODO: 15-06 decideGet')
}

/**
 * Apply response to cache:
 * - 200 → new entry from body + ETag + max-age (default 0 if missing)
 * - 304 → refresh storedAt to nowMs, keep body/etag/maxAge
 * - other → leave cache unchanged (return previous)
 */
export function applyResponse(
  prev: CacheEntry | undefined,
  status: number,
  body: string,
  headers: Record<string, string>,
  nowMs: number
): CacheEntry | undefined {
  // TODO
  throw new Error('TODO: 15-06 applyResponse')
}

/** Parse max-age from Cache-Control; default 0 */
export function parseMaxAge(cacheControl: string | undefined): number {
  // TODO
  throw new Error('TODO: 15-06 parseMaxAge')
}

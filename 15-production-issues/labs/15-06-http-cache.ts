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
  if (!entry) return { action: 'miss' }
  const freshUntil = entry.storedAt + entry.maxAgeSec * 1000
  if (freshUntil > nowMs) return { action: 'hit', body: entry.body }
  // Stale: only revalidate when we have an etag to send.
  if (entry.etag) return { action: 'revalidate', ifNoneMatch: entry.etag }
  return { action: 'miss' }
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
  if (status === 200) {
    const etag = headers.etag ?? headers.ETag
    const entry: CacheEntry = {
      body,
      storedAt: nowMs,
      maxAgeSec: parseMaxAge(headers['cache-control'] ?? headers['Cache-Control'])
    }
    if (etag !== undefined) entry.etag = etag
    return entry
  }
  if (status === 304 && prev) {
    // Not Modified: refresh freshness clock only.
    return { ...prev, storedAt: nowMs }
  }
  return prev
}

/** Parse max-age from Cache-Control; default 0 */
export function parseMaxAge(cacheControl: string | undefined): number {
  if (!cacheControl) return 0
  const m = /max-age\s*=\s*(\d+)/i.exec(cacheControl)
  return m ? Number(m[1]) : 0
}

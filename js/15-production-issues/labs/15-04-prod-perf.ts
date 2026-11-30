/**
 * Lab 15-04 — production perf smells as code
 *
 * 1) batchFetch: fix N+1 — one call with all ids, not per id
 * 2) selectVisible: avoid O(n^2) when filtering + mapping huge lists
 */

export type Row = { id: string; name: string; active: boolean }

/** Bad pattern (do not ship): for (id of ids) await fetchOne(id) */
export async function batchFetch(
  ids: string[],
  fetchMany: (ids: string[]) => Promise<Row[]>
): Promise<Row[]> {
  // One round-trip; reorder by requested ids and drop missing.
  const rows = await fetchMany(ids)
  const byId = new Map(rows.map((r) => [r.id, r]))
  const ordered: Row[] = []
  for (const id of ids) {
    const row = byId.get(id)
    if (row) ordered.push(row)
  }
  return ordered
}

/**
 * Return active rows whose name includes query (case-insensitive),
 * first `limit` items, without mutating input.
 * Must be O(n) — one pass preferred.
 */
export function selectVisible(rows: Row[], query: string, limit: number): Row[] {
  const q = query.toLowerCase()
  const out: Row[] = []
  // Single pass: filter + early stop at limit.
  for (const row of rows) {
    if (!row.active) continue
    if (!row.name.toLowerCase().includes(q)) continue
    out.push(row)
    if (out.length >= limit) break
  }
  return out
}

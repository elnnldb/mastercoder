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
  // TODO: single fetchMany; return rows in the same order as ids; skip missing
  throw new Error('TODO: batchFetch')
}

/**
 * Return active rows whose name includes query (case-insensitive),
 * first `limit` items, without mutating input.
 * Must be O(n) — one pass preferred.
 */
export function selectVisible(rows: Row[], query: string, limit: number): Row[] {
  // TODO
  throw new Error('TODO: selectVisible')
}

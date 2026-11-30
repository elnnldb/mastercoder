/**
 * Lab 09-01 — SRP + Dependency Inversion
 *
 * Refactor the god function into:
 * - pure domain: computeArchivePlan
 * - port: ReportFetcher interface
 * - service: ArchiveService that depends on the port (not concrete Http)
 */

export type ScanRef = { siteId: string; scanId: number }
export type ReportFormat = 'html' | 'pdf' | 'xml'

export type ArchivePlan = {
  scans: ScanRef[]
  formats: ReportFormat[]
}

/** Pure: decide what to pull. No I/O. */
export function computeArchivePlan(
  scans: ScanRef[],
  opts: { includePdf: boolean; includeXml: boolean }
): ArchivePlan {
  // TODO: always include html; add pdf/xml from opts; copy scans (no mutate)
  throw new Error('TODO: computeArchivePlan')
}

export interface ReportFetcher {
  fetch(scan: ScanRef, format: ReportFormat): Promise<Uint8Array>
}

export type StoredReport = {
  siteId: string
  scanId: number
  format: ReportFormat
  bytes: Uint8Array
}

/**
 * High-level policy: given a plan, fetch all reports via injected port.
 * Must not import/construct a concrete HTTP client here.
 */
export class ArchiveService {
  constructor(private readonly fetcher: ReportFetcher) {}

  async pull(plan: ArchivePlan): Promise<StoredReport[]> {
    // TODO
    throw new Error('TODO: ArchiveService.pull')
  }
}

/** Concrete adapter for tests / later real HTTP */
export class MemoryReportFetcher implements ReportFetcher {
  constructor(private readonly store: Map<string, Uint8Array>) {}

  async fetch(scan: ScanRef, format: ReportFormat): Promise<Uint8Array> {
    const key = `${scan.siteId}:${scan.scanId}:${format}`
    const v = this.store.get(key)
    if (!v) throw new Error(`missing ${key}`)
    return v
  }
}

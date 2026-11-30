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
  // Always html; optional formats from opts. Copy scans so callers can't mutate the plan.
  const formats: ReportFormat[] = ['html']
  if (opts.includePdf) formats.push('pdf')
  if (opts.includeXml) formats.push('xml')
  return { scans: scans.map((s) => ({ ...s })), formats }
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
    // Cartesian product of scans × formats through the injected port.
    const out: StoredReport[] = []
    for (const scan of plan.scans) {
      for (const format of plan.formats) {
        const bytes = await this.fetcher.fetch(scan, format)
        out.push({ siteId: scan.siteId, scanId: scan.scanId, format, bytes })
      }
    }
    return out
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

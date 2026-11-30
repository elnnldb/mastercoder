/**
 * Lab 10-01 — Factory + Adapter
 */

export type VendorScan = { scan_id: number; site_name: string; severity_score: number }
export type DomainScan = { id: number; site: string; severity: number }

/** Adapter: vendor payload → domain */
export function adaptScan(v: VendorScan): DomainScan {
  return { id: v.scan_id, site: v.site_name, severity: v.severity_score }
}

export interface Exporter {
  export(scans: DomainScan[]): string
}

export class JsonExporter implements Exporter {
  export(scans: DomainScan[]): string {
    return JSON.stringify(scans)
  }
}

export class CsvExporter implements Exporter {
  export(scans: DomainScan[]): string {
    // Header + one row per scan; fields match DomainScan keys.
    const lines = ['id,site,severity']
    for (const s of scans) {
      lines.push(`${s.id},${s.site},${s.severity}`)
    }
    return lines.join('\n')
  }
}

export type ExporterKind = 'json' | 'csv'

/** Factory */
export function createExporter(kind: ExporterKind): Exporter {
  if (kind === 'json') return new JsonExporter()
  if (kind === 'csv') return new CsvExporter()
  throw new Error(`unknown exporter: ${kind}`)
}

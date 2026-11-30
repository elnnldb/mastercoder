/**
 * Lab 10-01 — Factory + Adapter
 */

export type VendorScan = { scan_id: number; site_name: string; severity_score: number }
export type DomainScan = { id: number; site: string; severity: number }

/** Adapter: vendor payload → domain */
export function adaptScan(v: VendorScan): DomainScan {
  // TODO
  throw new Error('TODO: adaptScan')
}

export interface Exporter {
  export(scans: DomainScan[]): string
}

export class JsonExporter implements Exporter {
  export(scans: DomainScan[]): string {
    // TODO
    throw new Error('TODO: JsonExporter')
  }
}

export class CsvExporter implements Exporter {
  export(scans: DomainScan[]): string {
    // TODO: header id,site,severity then rows
    throw new Error('TODO: CsvExporter')
  }
}

export type ExporterKind = 'json' | 'csv'

/** Factory */
export function createExporter(kind: ExporterKind): Exporter {
  // TODO
  throw new Error('TODO: createExporter')
}

import { describe, expect, it } from 'vitest'
import { adaptScan, createExporter } from './10-01-factory-adapter'

describe('10-01 factory + adapter', () => {
  it('adapts vendor scan', () => {
    expect(
      adaptScan({ scan_id: 9, site_name: 'a.com', severity_score: 7.5 })
    ).toEqual({ id: 9, site: 'a.com', severity: 7.5 })
  })

  it('json + csv exporters via factory', () => {
    const scans = [{ id: 1, site: 'x', severity: 2 }]
    expect(JSON.parse(createExporter('json').export(scans))).toEqual(scans)
    expect(createExporter('csv').export(scans)).toBe('id,site,severity\n1,x,2')
  })
})

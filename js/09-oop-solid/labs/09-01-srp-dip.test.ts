import { describe, expect, it } from 'vitest'
import {
  ArchiveService,
  MemoryReportFetcher,
  computeArchivePlan
} from './09-01-srp-dip'

describe('09-01 SRP + DIP', () => {
  it('computeArchivePlan is pure and option-aware', () => {
    const scans = [{ siteId: 's1', scanId: 1 }]
    const plan = computeArchivePlan(scans, { includePdf: true, includeXml: false })
    expect(plan.formats).toEqual(['html', 'pdf'])
    expect(plan.scans).toEqual(scans)
    expect(plan.scans).not.toBe(scans)
  })

  it('ArchiveService uses injected fetcher', async () => {
    const store = new Map<string, Uint8Array>([
      ['s1:1:html', new Uint8Array([1])],
      ['s1:1:pdf', new Uint8Array([2])]
    ])
    const svc = new ArchiveService(new MemoryReportFetcher(store))
    const out = await svc.pull({
      scans: [{ siteId: 's1', scanId: 1 }],
      formats: ['html', 'pdf']
    })
    expect(out).toHaveLength(2)
    expect(out.map((r) => r.format).sort()).toEqual(['html', 'pdf'])
  })
})

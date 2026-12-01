import { describe, expect, it } from 'vitest'
import { auditElectronSplit, illegalApis } from './16-04-electron-graphs'

describe('16-04 electron graphs', () => {
  it('illegalApis for renderer', () => {
    expect(
      illegalApis({
        id: 'bad',
        graph: 'renderer',
        apis: ['document', 'fs']
      }).sort()
    ).toEqual(['fs'])
  })

  it('auditElectronSplit catches privilege mistakes', () => {
    const violations = auditElectronSplit(
      [
        { id: 'main', graph: 'main', apis: ['fs', 'BrowserWindow'] },
        { id: 'preload', graph: 'preload', apis: ['contextBridge', 'ipcRenderer'] },
        { id: 'ui', graph: 'renderer', apis: ['document', 'fs'] }
      ],
      { methods: ['archive.jobs', 'archive.jobs'] }
    )
    expect(violations.some((v) => /ui|renderer|fs/i.test(v))).toBe(true)
    expect(violations.some((v) => /unique|duplicate/i.test(v))).toBe(true)
  })

  it('clean split passes', () => {
    expect(
      auditElectronSplit(
        [
          { id: 'main', graph: 'main', apis: ['fs', 'path'] },
          { id: 'preload', graph: 'preload', apis: ['contextBridge'] },
          { id: 'ui', graph: 'renderer', apis: ['document', 'window'] }
        ],
        { methods: ['archive.jobs'] }
      )
    ).toEqual([])
  })
})

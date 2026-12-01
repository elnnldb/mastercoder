// @vitest-environment node
import { describe, expect, it } from 'vitest'
import { abortOnSignals, isShuttingDown } from './20-01-signal-abort'
import { EventEmitter } from 'node:events'

describe('20-01 signal abort', () => {
  it('aborts on injected signal', () => {
    const emitter = new EventEmitter()
    const signal = abortOnSignals(['SIGTERM', 'SIGINT'], emitter)
    expect(isShuttingDown(signal)).toBe(false)
    emitter.emit('SIGTERM')
    expect(signal.aborted).toBe(true)
  })

  it('inherits parent abort', () => {
    const parent = new AbortController()
    const emitter = new EventEmitter()
    const signal = abortOnSignals(['SIGTERM'], emitter, parent.signal)
    parent.abort()
    expect(signal.aborted).toBe(true)
  })

  it('starts aborted if parent already aborted', () => {
    const parent = new AbortController()
    parent.abort()
    const emitter = new EventEmitter()
    const signal = abortOnSignals(['SIGTERM'], emitter, parent.signal)
    expect(signal.aborted).toBe(true)
  })
})

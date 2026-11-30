import { describe, expect, it } from 'vitest'
import { compose, withRequestId, withTiming, type Ctx } from './10-03-middleware-chain'

describe('10-03 middleware', () => {
  it('runs chain in order', async () => {
    const handler = async (_ctx: Ctx) => ({ status: 200, body: 'ok' })
    const run = compose([withRequestId, withTiming], handler)
    const res = await run({ path: '/', headers: {} })
    expect(res.status).toBe(200)
    expect(res.body).toBe('ok (timed)')
  })

  it('withRequestId sets header before handler sees ctx', async () => {
    let seen = ''
    const run = compose([withRequestId], async (ctx) => {
      seen = ctx.headers['x-request-id'] ?? ''
      return { status: 200, body: 'x' }
    })
    await run({ path: '/', headers: {} })
    expect(seen.length).toBeGreaterThan(0)
  })
})

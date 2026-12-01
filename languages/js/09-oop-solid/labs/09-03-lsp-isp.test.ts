import { describe, expect, it, expectTypeOf } from 'vitest'
import {
  Duck,
  InMemoryJobs,
  Penguin,
  formatJobReport,
  migrateSouth,
  type JobReader,
  type Flyer
} from './09-03-lsp-isp'

describe('09-03 LSP + ISP', () => {
  it('migrateSouth only uses Flyer', () => {
    const duck = new Duck('Donald')
    expect(migrateSouth([duck])).toEqual(['Donald flies'])
    // Penguin is not a Flyer — compile-time. Runtime check: only ducks migrate.
    const penguin = new Penguin('Pingu')
    expect(penguin.swim()).toBe('Pingu swims')
    expectTypeOf(duck).toMatchTypeOf<Flyer>()
  })

  it('formatJobReport depends on JobReader only', async () => {
    const jobs = new InMemoryJobs()
    expect(await formatJobReport(jobs)).toBe('jobs: (none)')
    await jobs.enqueue('a')
    await jobs.enqueue('b')
    expect(await formatJobReport(jobs)).toBe('jobs: a, b')
    const readerOnly: JobReader = jobs
    expect(await formatJobReport(readerOnly)).toBe('jobs: a, b')
  })
})

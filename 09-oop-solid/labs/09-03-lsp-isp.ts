/**
 * Lab 09-03 — Liskov + Interface Segregation
 *
 * Bad: Bird with fly(); Penguin extends Bird and throws in fly().
 * Good: split capabilities into interfaces; compose.
 */

export interface Named {
  readonly name: string
}

export interface Flyer {
  fly(): string
}

export interface Swimmer {
  swim(): string
}

export class Duck implements Named, Flyer, Swimmer {
  constructor(readonly name: string) {}
  fly() {
    return `${this.name} flies`
  }
  swim() {
    return `${this.name} swims`
  }
}

export class Penguin implements Named, Swimmer {
  constructor(readonly name: string) {}
  swim() {
    return `${this.name} swims`
  }
}

/** Only Flyers — must not accept Penguin */
export function migrateSouth(birds: Flyer[]): string[] {
  // TODO
  throw new Error('TODO: migrateSouth')
}

/**
 * Segregated read vs write ports (ISP).
 * Clients that only list jobs should depend on JobReader only.
 */
export interface JobReader {
  list(): Promise<string[]>
}

export interface JobWriter {
  enqueue(id: string): Promise<void>
}

export class InMemoryJobs implements JobReader, JobWriter {
  private jobs: string[] = []
  async list() {
    return [...this.jobs]
  }
  async enqueue(id: string) {
    this.jobs.push(id)
  }
}

/** Depends only on JobReader — prove ISP by type + behavior */
export async function formatJobReport(reader: JobReader): Promise<string> {
  // TODO: return "jobs: a, b" or "jobs: (none)"
  throw new Error('TODO: formatJobReport')
}

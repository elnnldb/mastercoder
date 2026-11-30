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
  return birds.map((b) => b.fly())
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
  const jobs = await reader.list()
  // Empty list gets an explicit sentinel so UI never shows "jobs: ".
  return jobs.length === 0 ? 'jobs: (none)' : `jobs: ${jobs.join(', ')}`
}

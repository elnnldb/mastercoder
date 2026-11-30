#!/usr/bin/env node
import { spawnSync } from 'node:child_process'
import { readdirSync, existsSync } from 'node:fs'
import { join, dirname } from 'node:path'
import { fileURLToPath } from 'node:url'

const id = process.argv[2]
if (!id) {
  console.error('Usage: npm run lab -- <id>   e.g. npm run lab -- 00-01')
  process.exit(1)
}

if (!/^\d{2}-\d{2}$/.test(id)) {
  console.error(`Lab id must be XX-YY (got "${id}"). Example: 00-01`)
  process.exit(1)
}

const root = join(dirname(fileURLToPath(import.meta.url)), '..')
const modules = readdirSync(root).filter((d) => /^\d{2}-/.test(d))

/** Exact stem match: 00-01-closures.test.ts, not 00-010 or 10-01 when id=1 */
const testRe = new RegExp(`^${id}-.+\\.test\\.tsx?$`)

let match = null
for (const mod of modules) {
  const labsDir = join(root, mod, 'labs')
  if (!existsSync(labsDir)) continue
  for (const f of readdirSync(labsDir)) {
    if (testRe.test(f)) {
      match = join(labsDir, f)
      break
    }
  }
  if (match) break
}

// Written kata (markdown) — no vitest file
if (!match) {
  for (const mod of modules) {
    const labsDir = join(root, mod, 'labs')
    if (!existsSync(labsDir)) continue
    const md = readdirSync(labsDir).find((f) => f.startsWith(`${id}-`) && f.endsWith('.md'))
    if (md) {
      console.log(`Lab ${id} is a written kata: ${join(labsDir, md)}`)
      console.log('Create your answers file as directed in that markdown (no vitest).')
      process.exit(0)
    }
  }
  console.error(`No lab found for id: ${id}`)
  process.exit(1)
}

console.log(`Running ${match}`)
const vitestBin = join(root, 'node_modules', '.bin', 'vitest')
const r = spawnSync(vitestBin, ['run', match], {
  stdio: 'inherit',
  cwd: root
})
process.exit(r.status ?? 1)

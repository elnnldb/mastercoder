#!/usr/bin/env node
import { readFileSync, existsSync, readdirSync } from 'node:fs'
import { join, dirname } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = join(dirname(fileURLToPath(import.meta.url)), '..')
const trackPath = join(root, 'progress', 'TRACK.md')
const track = readFileSync(trackPath, 'utf8')

const items = [...track.matchAll(/^- \[([ xX])\] (\d{2}-\d{2})\b(.*)$/gm)].map((m) => ({
  done: m[1].toLowerCase() === 'x',
  id: m[2],
  title: m[3].trim()
}))

const capstones = [...track.matchAll(/^- \[([ xX])\] ([a-z0-9-]+)$/gm)]
  .map((m) => ({ done: m[1].toLowerCase() === 'x', id: m[2] }))
  .filter((c) => !/^\d{2}-\d{2}$/.test(c.id))

const labDone = items.filter((i) => i.done).length
const labTotal = items.length
const capDone = capstones.filter((c) => c.done).length

console.log(`JS Master progress`)
console.log(`  Labs:      ${labDone}/${labTotal}`)
console.log(`  Capstones: ${capDone}/${capstones.length}`)
console.log(`  Note: TODO throws in lab files are YOUR exercises (see WHY_TODOS.md)`)
console.log(`  Remaining:`)
for (const i of items.filter((x) => !x.done).slice(0, 12)) {
  console.log(`    - ${i.id} ${i.title}`)
}
if (items.filter((x) => !x.done).length > 12) {
  console.log(`    … +${items.filter((x) => !x.done).length - 12} more`)
}

// Sanity: every XX-YY in TRACK has a lab file
const modules = readdirSync(root).filter((d) => /^\d{2}-/.test(d))
const missing = []
for (const i of items) {
  let found = false
  for (const mod of modules) {
    const labsDir = join(root, mod, 'labs')
    if (!existsSync(labsDir)) continue
    if (readdirSync(labsDir).some((f) => f.startsWith(`${i.id}-`))) {
      found = true
      break
    }
  }
  if (!found) missing.push(i.id)
}
if (missing.length) {
  console.error(`\nMissing lab files for: ${missing.join(', ')}`)
  process.exit(1)
}

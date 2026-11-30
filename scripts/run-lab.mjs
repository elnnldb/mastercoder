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

const root = join(dirname(fileURLToPath(import.meta.url)), '..')
const modules = readdirSync(root).filter((d) => /^\d{2}-/.test(d))

let match = null
for (const mod of modules) {
  const labsDir = join(root, mod, 'labs')
  if (!existsSync(labsDir)) continue
  for (const f of readdirSync(labsDir)) {
    if (f.startsWith(id) && (f.endsWith('.test.ts') || f.endsWith('.test.tsx'))) {
      match = join(labsDir, f)
      break
    }
  }
  if (match) break
}

if (!match) {
  console.error(`No lab found for id: ${id}`)
  process.exit(1)
}

console.log(`Running ${match}`)
const r = spawnSync('npx', ['vitest', 'run', match], { stdio: 'inherit', cwd: root, shell: true })
process.exit(r.status ?? 1)

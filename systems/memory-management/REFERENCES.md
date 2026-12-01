# Standards & references — memory-management

| Module | Standard / doc | Notes |
|--------|----------------|-------|
| `00-memory-mindset` | Rust ownership (The Book ch. 4); GC vs manual memory surveys | labs |
| `01-stack-heap-accounting` | Stack depth limits; heap charge ledgers | labs |
| `02-arena-bump-alloc` | Bump/arena allocation patterns | labs |
| `03-freelist-sketch` | dlmalloc/tcmalloc free-list design (conceptual) | labs |
| `04-slab-class-sizes` | Slab size-class tables | labs |
| `05-alignment-padding` | Rust Layout; ABI alignment | labs |
| `06-uaf-detect-sketch` | Generation/epoch tagging (conceptual) | labs |
| `07-double-free-detect` | Quarantine / alloc bitmap sketches | labs |
| `08-leak-budget-watermark` | RSS watermark budgets | labs |
| `09-numa-locality-hint` | NUMA first-touch policy | labs |
| `10-huge-page-policy` | THP/hugetlb alignment policy | labs |
| `11-oom-fail-closed` | Fallible allocation policies | labs |
| `12-compaction-relocate` | Compacting relocation (conceptual) | labs |
| `13-delivery-memory-gate` | Memory readiness checklist | labs |

Companions: `languages/c dynamic-alloc, systems/compute arenas, languages/rust ownership`

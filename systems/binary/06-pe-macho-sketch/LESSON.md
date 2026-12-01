# 06 — PE + Mach-O sketch

> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

Windows and macOS loaders reject “almost right” images: bad MZ/`e_lfanew`, missing PE signature, or wrong Mach-O magic. Cross-build CI that only smoke-tests ELF will ship a PE that Explorer cannot load — triage starts at these fixed headers.

## Mental model

PE: DOS stub → `e_lfanew` → NT headers. Mach-O: magic selects 32/64 and endianness before any load command.

## Diagram

```text
  PE (sketch):
  [MZ …]·······[at e_lfanew]──► "PE\0\0" | COFF | OptionalHeader …
   ↑
   DOS header; e_lfanew = file offset of NT signature

  Mach-O 64 (LE host view of MH_MAGIC_64 = 0xFEEDFACF):
  bytes: CF FA ED FE | cputype | cpusubtype | filetype | ncmds | …
         └─ magic ─┘

  Gate: magic/signature first → then machine / ncmds
```

## Labs

- `06-01` — PE DOS + NT signature via `e_lfanew` (`lab_06_01_pe_dos_nt.c`)
- `06-02` — Mach-O 64 header magic (`lab_06_02_macho_header.c`)

```bash
make lab ID=06-01
```

Bounds-check `e_lfanew` before reading the PE signature. Treat unknown magic as hard failure.

## Common mistakes

Assuming DOS header is always 64 bytes of useful data; not validating `e_lfanew + 4 ≤ n`; comparing Mach-O magic as a string; forgetting LE byte order of `0xFEEDFACF`.

## Checkpoint

1. What is `e_lfanew` and why must you bounds-check it?
2. What are the LE memory bytes for `MH_MAGIC_64` (`0xFEEDFACF`)?
3. Which two ASCII bytes start a PE/DOS image, and which four mark NT headers?
4. Why parse magic before trusting `ncmds` / optional-header size?
5. How does FIDELITY constrain using these labs against real OS loaders?

## Standards

- **PRIMARY:** Microsoft PE/COFF; Apple Mach-O
- See also track [REFERENCES.md](../REFERENCES.md)

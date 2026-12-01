# 04 — ELF headers / sections

Loaders, sanitizers, and “why won’t this binary run” triage all start at the ELF header. Wrong `EI_CLASS` / `e_machine`, or trusting section counts without bounds, turns a corrupt object into a crash in the dynamic linker — often only on the CI image that actually ships ELF.

## Mental model

ELF64: fixed `Ehdr`, then section header table. Magic and class gate everything else; section types tell you what each blob means.

## Diagram

```text
  File:
  ┌──────────────── Ehdr (64 bytes) ────────────────┐
  │ 7F E L F | EI_CLASS=2 (64) | EI_DATA=1 (LE) …   │
  │ e_machine | e_entry | e_shoff | e_shnum …        │
  └──────────────────────────────────────────────────┘
           │
           ▼  e_shoff
  ┌── Shdr[0] ──┐ ┌── Shdr[1] ──┐ …
  │ sh_type     │ │ SHT_PROGBITS│
  │ sh_offset   │ │ sh_size     │
  │ sh_name …   │ │ …           │
  └─────────────┘ └─────────────┘

  Common sh_type: 1=PROGBITS  2=SYMTAB  3=STRTAB  8=NOBITS
```

## Labs

- `04-01` — Parse ELF64 Ehdr view (`lab_04_01_elf64_ehdr.c`)
- `04-02` — Section header types (`lab_04_02_elf64_shdr.c`)

```bash
make lab ID=04-01
```

Validate magic before reading machine/entry. Treat short buffers as parse failures, not partial success.

## Common mistakes

Hard-coding host `Elf64_Ehdr` without checking size; ignoring `EI_DATA`; confusing program headers (`Phdr`) with section headers (`Shdr`); using `e_shnum` without verifying table fits in file.

## Checkpoint

1. What is `EI_CLASS` for 64-bit ELF?
2. What value is `SHT_PROGBITS`?
3. Which four bytes must match before you trust any other field?
4. Why check `n >= 64` before parsing an ELF64 Ehdr sketch?
5. How does `e_shoff` relate to where you start reading section headers?

## Standards

- **PRIMARY:** System V ABI / TIS ELF
- See also track [REFERENCES.md](../REFERENCES.md)

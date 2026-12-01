# Start here

Goal: **hardcore mastery** of assembly on **macOS arm64** (Apple Silicon) with a C harness — learn the hard way. x86-64 is taught as a portable mental model / decode tables when native x86 cannot run.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## Session 1

```bash
cd mastercoder/assembly
make lab ID=00-01
```

1. Skim `HARDCORE_PROGRAMMER.md`
2. Read `00-asm-mindset/LESSON.md`
3. Study and re-type `00-01` / next lab
4. Mark `progress/TRACK.md` only when you can teach it

## Path

```
00–01   mindset → aarch64 mov/add/cmp/b
02–07   AAPCS64 → frames → ldr/str → loops → bits → leaf/nonleaf
08–10   x86 mental model → clang inline asm → NEON sketch
11–15   nm/link → objdump parse → canary awareness → ABI → delivery
projects/  proof
```

## Next action

Open `00-asm-mindset/lab_00_01_register_roles.c`, run `make lab ID=00-01`, blank and rebuild.

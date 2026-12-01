# Start here

Goal: **hardcore mastery** of binary formats — learn the hard way.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## Session 1

```bash
cd mastercoder/binary
make lab ID=00-01
```

1. Skim `HARDCORE_PROGRAMMER.md`
2. Read `00-bits-bytes-endian/LESSON.md`
3. Study and re-type `00-01` … `00-04` (bitwise depth)
4. Mark `progress/TRACK.md` only when you can teach it

## Path

```
00–03   bits (ops/rotate/bitfields) → structs → TLV
04–06   ELF / relocs / PE+Mach-O
07–09   serialization / integrity / disasm
10–14   awareness / cores / safety / fuzz / delivery
15      bitwise advanced (branchless / SWAR / packing)
projects/  proof
```

## Next action

Open `00-bits-bytes-endian/lab_00_01_bit_ops.c`, run `make lab ID=00-01`, blank and rebuild.

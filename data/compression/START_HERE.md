# Start here

Goal: **hardcore mastery** of data compression — ratios, entropy coding, LZ windowing, DEFLATE/zlib/gzip framing — learn the hard way in Rust.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## Session 1

```bash
cd mastercoder/compression
make lab 00-01
# or: cargo test -p m00_compression_mindset
```

1. Skim `HARDCORE_PROGRAMMER.md`
2. Read `00-compression-mindset/LESSON.md`
3. Study and re-type `00-01` / next lab
4. Mark `progress/TRACK.md` only when you can teach it

## Path

```
00–03   mindset → RLE → Huffman → canonical codes
04–08   LZ77 → LZSS → DEFLATE blocks → zlib → gzip
09–12   dictionaries → CRC → streaming → sniff
13–15   goldens → zip-bomb caps → codec API delivery
projects/  proof
```

## Next action

Open `00-compression-mindset/src/lab_00_01_*.rs`, run `make lab 00-01`, blank and rebuild.

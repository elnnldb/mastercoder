# Progress tracker

Mark `[x]` when green **and** you can explain without looking.

## 00 — compression mindset
- [ ] 00-01 Ratio metrics
- [ ] 00-02 Speed/CPU tradeoff sketch

## 01 — RLE
- [ ] 01-01 RLE encode
- [ ] 01-02 RLE decode

## 02 — Huffman tree
- [ ] 02-01 Freq → tree
- [ ] 02-02 Emit bit codes

## 03 — canonical Huffman
- [ ] 03-01 Code lengths
- [ ] 03-02 Canonical assign

## 04 — LZ77 window
- [ ] 04-01 Find match
- [ ] 04-02 Emit tokens

## 05 — LZSS sketch
- [ ] 05-01 Encode flags
- [ ] 05-02 Decode tokens

## 06 — DEFLATE blocks
- [ ] 06-01 Parse BFINAL/BTYPE
- [ ] 06-02 Stored block sketch

## 07 — zlib wrapper
- [ ] 07-01 CMF/FLG parse
- [ ] 07-02 Adler-32

## 08 — gzip members
- [ ] 08-01 Header parse
- [ ] 08-02 Trailer CRC/ISIZE

## 09 — dictionary preset
- [ ] 09-01 Dict id
- [ ] 09-02 Preset apply sketch

## 10 — integrity CRC
- [ ] 10-01 CRC-32 update
- [ ] 10-02 Verify

## 11 — streaming inflate
- [ ] 11-01 Chunk pump
- [ ] 11-02 Need-input state

## 12 — format sniff
- [ ] 12-01 Magic detect
- [ ] 12-02 Reject ambiguous

## 13 — XP goldens
- [ ] 13-01 Table vectors
- [ ] 13-02 Mutate detect

## 14 — zip-bomb awareness
- [ ] 14-01 Max output cap
- [ ] 14-02 Ratio guard

## 15 — delivery codec API
- [ ] 15-01 Codec trait
- [ ] 15-02 Semver surface

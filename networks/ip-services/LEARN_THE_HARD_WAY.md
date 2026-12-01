# Learn the Hard Way — IP services (classic protocols)

Every lab is a **complete, annotated example** with `#[cfg(test)]`.

```
1. READ   LESSON.md + lab header
2. RUN    make lab XX-YY   # or cargo test -p <crate>
3. TRACE  header fields / TLV / NLRI on paper vs golden bytes
4. BLANK  delete bodies
5. BUILD  re-implement until green
6. TEACH  explain; mark TRACK.md
7. WAIT   48h → blind redo
```

**Hardcore = example → understanding → deletion → reconstruction.**

Stay on **structure + validation**: RFC 792/1035/4034/2131/8415/5905/4271/3416
and LLDP/OSPF industry sketches — **no** amplification attack PoCs, DDoS
recipes, or crypto forges. Fail closed on oversize counts and bad lengths.

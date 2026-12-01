# Start here

Goal: **hardcore mastery** of **unified format logging** — structured schemas,
correlation, redaction, sampling, routing — learn the hard way in Rust.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## Scope

This track is **host-testable**. ECS / OTel / syslog / W3C are industry
references — labs use teaching sketches, not production collectors or SIEM
products.

**Safety:** redact PII/secrets before emit — never log secrets; defense only.

## Session 1

```bash
cd mastercoder/engineering/unified-logging
make lab 00-01
# or: cargo test -p m00_logging_mindset --lib
```

1. Skim `HARDCORE_PROGRAMMER.md`
2. Read `00-logging-mindset/LESSON.md`
3. Study and re-type `00-01` / next lab
4. Mark `progress/TRACK.md` only when you can teach it

## Path

```
00–04   mindset → core fields → severity → JSON line → ECS-like
05–09   OTel attrs → correlation → propagation → redact → sampling
10–14   multi-sink → backpressure → clock skew → schema migrate → audit
15–16   field index → delivery conformance gate
projects/  proof
```

## Next action

Open `00-logging-mindset/src/lab_00_01_unstructured_vs_structured.rs`, run
`make lab 00-01`, blank and rebuild.

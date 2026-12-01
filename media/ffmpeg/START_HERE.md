# Start here

Goal: **hardcore mastery** of FFmpeg / media pipelines — containers, bitstreams, timelines, filters, and defensive parsers — learn the hard way in portable C11.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## Session 1

```bash
cd mastercoder/ffmpeg
make lab ID=00-01
```

1. Skim `HARDCORE_PROGRAMMER.md`
2. Read `00-media-mindset/LESSON.md`
3. Study and re-type `00-01` / next lab
4. Mark `progress/TRACK.md` only when you can teach it

## Path

```
00–03   mindset → FourCC → NAL framing → MPEG-TS PSI
04–07   ISO BMFF → AVCC/HVCC → ADTS AAC → PTS/DTS
08–11   BSF → transcode graph → libav map → filters
12–16   hwaccel → goldens → partial → DoS caps → CLI parity
projects/  proof
```

## Note

Core suite is **host-testable without the ffmpeg binary**. If `ffprobe` is installed, optionally compare probe fields with module 16 summaries — never required for `make test`.

## Next action

Open `00-media-mindset/lab_00_01_demux_vs_decode.c`, run `make lab ID=00-01`, blank and rebuild.

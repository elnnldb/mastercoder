# FFmpeg / Media Pipeline — hardcore track

Become expert at **media containers and bitstreams** in portable C11:
demux vs decode mindset, FourCC/codec IDs, Annex-B vs length-prefix NAL,
MPEG-TS PSI sketch, ISO BMFF box walk, AVCC/HVCC extradata, ADTS AAC,
PTS/DTS timelines, bitstream filters, transcode graphs, libav naming,
filter graphs, hwaccel awareness, golden packets, partial parse,
parser DoS caps, and CLI/probe parity — all host-runnable (`make test`)
**without requiring the ffmpeg binary**.

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)

```bash
cd mastercoder/ffmpeg
make lab ID=00-01
make test
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [Media mindset](./00-media-mindset/) | Demux vs decode; container map |
| 01 | [FourCC / codec IDs](./01-fourcc-codec-ids/) | Pack FourCC; codec table |
| 02 | [NAL framing](./02-annexb-vs-length-prefix-nal/) | Annex-B vs length-prefix |
| 03 | [MPEG-TS PSI](./03-mpegts-psi-sketch/) | Sync/PID; PAT sketch |
| 04 | [ISO BMFF](./04-isom-box-walk/) | Box header; ftyp brands |
| 05 | [AVCC/HVCC](./05-avcc-hvcc-sketch/) | Extradata sketches |
| 06 | [ADTS AAC](./06-audio-adts-aac-sketch/) | Header + frame length |
| 07 | [PTS/DTS](./07-pts-dts-timeline/) | Order + timebase |
| 08 | [Bitstream filters](./08-bitstream-filter-mental/) | BSF map; mp4toannexb |
| 09 | [Transcode graph](./09-transcode-pipeline-graph/) | Nodes + encode params |
| 10 | [libav map](./10-libav-naming-map/) | format vs codec |
| 11 | [Filter graph](./11-filter-graph-sketch/) | Chain + scale |
| 12 | [HWAccel](./12-hwaccel-awareness/) | Names + frames ctx |
| 13 | [XP goldens](./13-xp-golden-packets/) | Tables + mutate |
| 14 | [Partial](./14-production-partial/) | Assemble + need-more |
| 15 | [Parser DoS](./15-security-parser-dos/) | Size/count caps |
| 16 | [CLI parity](./16-delivery-cli-parity/) | Probe + flag checklist |

## Rules

- Labs use **self-built** buffers — no proprietary media required.
- Core suite does **not** shell out to `ffmpeg`/`ffprobe`.
- Security module is **defensive caps** only — no weaponized parsers.

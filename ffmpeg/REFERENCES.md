# Standards & references — FFmpeg / media pipeline

| Module | Standard / doc | Notes |
|--------|----------------|-------|
| `00-media-mindset` | FFmpeg documentation (demux/decode pipeline) — industry | Roles before flags |
| `01-fourcc-codec-ids` | ISO BMFF FourCC practice; ITU-T H.264/H.265 naming | Codec id tables |
| `02-annexb-vs-length-prefix-nal` | **ITU-T H.264** / **H.265** NAL unit high-level framing | Annex-B start codes vs length-prefix |
| `03-mpegts-psi-sketch` | **ISO/IEC 13818-1** (MPEG-2 Systems / TS) | Sync 0x47, PID, PAT/PMT sketch |
| `04-isom-box-walk` | **ISO/IEC 14496-12** (ISO BMFF) | Box size/type; ftyp |
| `05-avcc-hvcc-sketch` | **ISO/IEC 14496-15** (AVC/HEVC file format) | AVCC/HVCC extradata |
| `06-audio-adts-aac-sketch` | **ISO/IEC 14496-3** AAC; ADTS industry framing | Syncword + frame length |
| `07-pts-dts-timeline` | ISO/IEC 14496-12 timing; FFmpeg timebase practice | PTS/DTS + rescale |
| `08-bitstream-filter-mental` | FFmpeg bitstream filters docs — industry | mp4toannexb mental model |
| `09-transcode-pipeline-graph` | FFmpeg transcoding docs — industry | Demux→decode→encode→mux |
| `10-libav-naming-map` | FFmpeg libraries docs — industry | libavformat/codec/filter/… |
| `11-filter-graph-sketch` | FFmpeg libavfilter docs — industry | Filter chains |
| `12-hwaccel-awareness` | FFmpeg HWAccel docs — industry | Names + frames context sketch |
| `13-xp-golden-packets` | Industry practice (golden vectors) | Characterization |
| `14-production-partial` | Industry defensive parsing | Need-more / assemble |
| `15-security-parser-dos` | Defensive parser practice | Size/count caps |
| `16-delivery-cli-parity` | FFmpeg / ffprobe CLI docs — industry | Probe summary parity |

Primary normative anchors: **ISO/IEC 14496-12**, **ITU-T H.264/H.265** (high-level NAL), **ISO/IEC 13818-1**, **ISO/IEC 14496-15**, plus FFmpeg project documentation for toolchain naming.

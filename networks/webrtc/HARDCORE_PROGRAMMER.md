# Hardcore programmer alignment — WebRTC

Not “paste a getUserMedia demo.” **Own the real-time path** — peer states, SDP
types, ICE gather/check/nominate, DTLS-SRTP fingerprint policy, RTP/RTCP, jitter
& NACK, simulcast RID, SFU forward/SSRC rewrite, datachannels, BWE, TURN relay
fields, consent freshness, call QoS scores.

## Scope wall

| In scope (labs) | Later / out of lab scope |
|-----------------|--------------------------|
| PC state transitions | Full libwebrtc / browser stack |
| SDP type + non-empty sdp | Full SDP parser / m-line negotiate |
| ICE foundation/priority | Full ICE agent + STUN binding |
| Check + nominate | Trickle ICE / continuous nomination |
| Fingerprint policy fields | Real DTLS handshake / key forge (**forbidden**) |
| RTP PT/seq/ts/ssrc | Full packetization / codecs |
| RTCP RR fraction lost | Full RTCP compound packets |
| Jitter reorder + late drop | Production adaptive jitter buffers |
| Seq gap → NACK | Full RTX payload retransmit |
| RID layer select | Full SVC/simulcast encoders |
| SFU forward + SSRC map | Production SFU (mediasoup/livekit) |
| DC label/ordered | Full SCTP assoc |
| Loss → bitrate + clamp | Full GCC / transport-cc |
| TURN relay addr fields | Live TURN servers |
| Consent freshness gate | Full RFC 7675 timers in stack |
| MOS-like score sketch | ITU E-model certified MOS |

## How the pieces fit

```
00 Mindset ──► 01 SDP ──► 02 ICE gather ──► 03 Checks ──► 04 DTLS-SRTP policy
        │
        └──── 05 RTP ──► 06 RTCP ──► 07 Jitter ──► 08 NACK ──► 09 Simulcast
                              │
         10 SFU ──► 11 DataChannel ──► 12 BWE ──► 13 TURN ──► 14 Consent ──► 15 QoS
```

## Tooling

| Command | Purpose |
|---------|---------|
| `make lab 00-01` | Test one lab filter |
| `./scripts/run-lab.sh 00-01` | Same |
| `make test` / `cargo test --workspace --lib` | All modules |
| `make progress` | TRACK reminder |

## Capstones

See [`projects/README.md`](./projects/README.md).

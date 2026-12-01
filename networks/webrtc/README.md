# WebRTC — hardcore **real-time media / data peer engineering** (Rust)

Become expert at **WebRTC systems** in Rust: peer-connection mindset (media vs
data), JSEP SDP offer/answer fields, ICE candidate gather (foundation/component/
priority), connectivity checks + nominated pairs, DTLS-SRTP fingerprint *policy*
(no crypto forge), RTP header PT/seq/ts/ssrc, RTCP RR fraction lost, jitter
buffer reorder + late drop, NACK from seq gaps, simulcast RID select, SFU
forward + SSRC rewrite mental model, DataChannel label/ordered, bandwidth
estimate (loss → bitrate), TURN allocate relay fields, ICE consent freshness,
and MOS-like call quality metrics — all **host-testable**
(`cargo test --workspace --lib`).

## Ethics

**DEFENSIVE / INTEROP ONLY.** Teach protocol structure and quality controls.
This track never includes forging DTLS/SRTP, unauthorized call interception, or
abuse of TURN relays.

## Links

- Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
- Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)
- Start: [START_HERE.md](./START_HERE.md)
- Standards: [REFERENCES.md](./REFERENCES.md)

```bash
cd mastercoder/networks/webrtc
make lab 00-01
cargo test --workspace --lib
```

## Curriculum map

| # | Module | Outcome |
|---|--------|---------|
| 00 | [WebRTC mindset](./00-webrtc-mindset/) | Peer connection; media vs data |
| 01 | [SDP offer/answer](./01-sdp-offer-answer-sketch/) | type/sdp fields |
| 02 | [ICE gather](./02-ice-candidate-gather-sketch/) | foundation/component/priority |
| 03 | [ICE checks](./03-ice-connectivity-check-sketch/) | nominated pair |
| 04 | [DTLS-SRTP policy](./04-dtls-srtp-policy-sketch/) | fingerprint fields |
| 05 | [RTP header](./05-rtp-header-parse-sketch/) | PT/seq/ts/ssrc |
| 06 | [RTCP RR](./06-rtcp-rr-sketch/) | fraction lost |
| 07 | [Jitter buffer](./07-jitter-buffer-sketch/) | reorder + late drop |
| 08 | [NACK/RTX](./08-nack-rtx-sketch/) | seq gap → nack |
| 09 | [Simulcast RID](./09-simulcast-rid-sketch/) | layer select |
| 10 | [SFU forward](./10-sfu-forward-sketch/) | ssrc rewrite mental |
| 11 | [DataChannel](./11-datachannel-sctp-sketch/) | label/ordered |
| 12 | [BWE](./12-bandwidth-estimate-sketch/) | loss → target bitrate |
| 13 | [TURN allocate](./13-turn-allocate-sketch/) | relay addr fields |
| 14 | [Consent freshness](./14-security-consent-freshness/) | ICE consent |
| 15 | [Call QoS](./15-delivery-call-quality-metrics/) | MOS-like score sketch |

## Capstones

See [`projects/`](./projects/).

## Rules

- Rust only; host-testable sketches — fixtures/mocks.
- Complete reference labs — blank & rebuild yourself (LTHW).
- Defensive/interop only — no crypto forge or call abuse.
- RFCs/W3C are vocabulary — labs are structural sketches, not full stacks.

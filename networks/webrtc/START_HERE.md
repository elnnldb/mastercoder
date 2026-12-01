# Start here

Goal: **hardcore mastery** of **WebRTC** — peer connections, SDP/ICE, RTP/RTCP,
jitter/NACK, simulcast/SFU, datachannels, BWE, TURN, consent, call QoS — learn
the hard way in Rust.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## Scope

This track is **host-testable without browsers or live TURN servers**. Real
WebRTC stacks (browser, libwebrtc, Pion) are industry references — labs use
fixtures/mocks.

**Ethics:** defensive/interop only — no crypto forge or unauthorized capture.

## Session 1

```bash
cd mastercoder/networks/webrtc
make lab 00-01
# or: cargo test -p m00_webrtc_mindset --lib
```

1. Skim `HARDCORE_PROGRAMMER.md`
2. Read `00-webrtc-mindset/LESSON.md`
3. Study and re-type `00-01` / next lab
4. Mark `progress/TRACK.md` only when you can teach it

## Path

```
00–04   mindset → SDP → ICE gather → checks → DTLS-SRTP policy
05–09   RTP → RTCP RR → jitter → NACK → simulcast
10–15   SFU → datachannel → BWE → TURN → consent → QoS
projects/  proof
```

## Next action

Open `00-webrtc-mindset/src/lab_00_01_peer_connection.rs`, run `make lab 00-01`, blank and rebuild.

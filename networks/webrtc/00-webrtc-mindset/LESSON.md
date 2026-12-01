# 00 — WebRTC mindset

**DEFENSIVE / INTEROP ONLY — host-testable WebRTC protocol sketches. No crypto forge, call interception abuse, or unauthorized media capture.**

WebRTC is a peer-connection system with separate media and data planes. Own the lifecycle before packet details.

## Mental model

peer connection; media vs data

## Diagram

```text
  PeerConnection
        New → Connecting → Connected → Closed
                │
        ┌───────┴────────┐
        ▼                ▼
     MediaTrack      DataChannel
     (audio/video)    (SCTP)
```

## Labs

- `00-01` — Peer connection states (`lab_00_01_peer_connection`)
- `00-02` — Media vs data (`lab_00_02_media_vs_data`)

```bash
make lab 00-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary?

## Standards

- **PRIMARY:** WebRTC W3C — RTCPeerConnection concepts
- See also track [REFERENCES.md](../REFERENCES.md)

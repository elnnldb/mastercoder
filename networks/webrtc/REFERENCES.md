# Standards & references — WebRTC

| Module | Standard / doc | Notes |
|--------|----------------|-------|
| `00-webrtc-mindset` | **WebRTC W3C** | PeerConnection; media vs data |
| `01-sdp-offer-answer-sketch` | **RFC 8829** JSEP | type/sdp |
| `02-ice-candidate-gather-sketch` | **RFC 8445** ICE | foundation/component/priority |
| `03-ice-connectivity-check-sketch` | **RFC 8445** ICE | checks / nominate |
| `04-dtls-srtp-policy-sketch` | **RFC 3711** SRTP; fingerprint practice | Structure only |
| `05-rtp-header-parse-sketch` | **RFC 3550** RTP | PT/seq/ts/ssrc |
| `06-rtcp-rr-sketch` | **RFC 3550** RTP | RR fraction lost |
| `07-jitter-buffer-sketch` | RTP jitter practice; RFC 3550 | reorder / late drop |
| `08-nack-rtx-sketch` | RTP/AVPF NACK concepts (RFC 4585) | gap → nack |
| `09-simulcast-rid-sketch` | WebRTC simulcast / RID | layer select |
| `10-sfu-forward-sketch` | SFU architecture (industry) | forward / SSRC |
| `11-datachannel-sctp-sketch` | WebRTC DataChannel | label/ordered |
| `12-bandwidth-estimate-sketch` | GCC / BWE practice | loss → bitrate |
| `13-turn-allocate-sketch` | **RFC 8656** TURN | relay addr |
| `14-security-consent-freshness` | **RFC 7675** ICE consent | freshness |
| `15-delivery-call-quality-metrics` | Call QoS / MOS practice | score sketch |

Primary anchors:

- **[RFC 8829](https://www.rfc-editor.org/rfc/rfc8829)** — JSEP
- **[RFC 8445](https://www.rfc-editor.org/rfc/rfc8445)** — ICE
- **[RFC 3550](https://www.rfc-editor.org/rfc/rfc3550)** — RTP
- **[RFC 3711](https://www.rfc-editor.org/rfc/rfc3711)** — SRTP
- **[WebRTC W3C](https://www.w3.org/TR/webrtc/)** — peer connection / media APIs
- **[RFC 7675](https://www.rfc-editor.org/rfc/rfc7675)** — ICE consent freshness
- **[RFC 8656](https://www.rfc-editor.org/rfc/rfc8656)** — TURN

# 13 — WebPush/VAPID envelope

Host-testable messaging-ext **core** (authorized lab / interop only). Specs are industry references.

## Mental model

Authorization + endpoint fields — no crypto forge.

## Labs

- `13-01` — WebPush envelope (`lab_13_01_webpush_envelope`)
- `13-02` — APNs/FCM fields (`lab_13_02_apns_fcm_fields`)

```bash
make lab 13-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep algorithms real (not string catalogs)?

## Standards

- **PRIMARY:** RFC 8030 WebPush / VAPID industry
- See also track [REFERENCES.md](../REFERENCES.md)

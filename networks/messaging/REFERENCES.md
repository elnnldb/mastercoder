# Standards & references — messaging protocols / SMSC

| Module | Standard / doc | Notes |
|--------|----------------|-------|
| `00-messaging-mindset` | Store-and-forward / pub-sub / SMSC industry practice | Placement semantics |
| `01-smpp-pdu-header` | **SMPP 3.4 / 5.0** PDU header | command_length/id/status/seq |
| `02-smpp-bind-transmit` | **SMPP 3.4 / 5.0** bind_transmitter | system_id, password, system_type |
| `03-smpp-submit-sm` | **SMPP 3.4 / 5.0** submit_sm | destination_addr, short_message |
| `04-smpp-deliver-sm-receipt` | **SMPP 3.4 / 5.0** deliver_sm / DLR | id/stat/err receipt fields |
| `05-smsc-routing-sketch` | SMSC routing / MSISDN prefix practice (industry) | Longest-prefix route |
| `06-gsm-03.40-tpdu-sketch` | **GSM 03.40** / **3GPP TS 23.040** SMS | SMS-SUBMIT TPDU fields |
| `07-ussd-map-sketch` | MAP/USSD high-level (synthetic) | Invoke/return sketch only |
| `08-amqp-basic-publish-consume` | **OASIS AMQP** 1.0 | Routing key + ack deeper than protocols track |
| `09-mqtt-pub-sub-qos` | **MQTT OASIS** | QoS 0/1 gate |
| `10-xmpp-stanza-sketch` | **RFC 6120** / **RFC 6121** XMPP | message/presence/iq |
| `11-webhook-signed-delivery` | **RFC 2104** HMAC | Signed delivery header + retry |
| `12-idempotency-dedup` | Idempotent delivery industry practice | message-id window |
| `13-throttle-credit-window` | SMPP windowing / rate (industry) | Outstanding PDU credit |
| `14-partial-pdu-reassembly` | Stream framing / need-more-bytes | command_length reassembly |
| `15-delivery-conformance-receipts` | DLR / receipt status matrices (industry) | Final vs intermediate |

Primary anchors:

- **SMPP 3.4 / 5.0** (SMPP Developers Forum / industry) — PDU layout, bind, submit_sm, deliver_sm
- **[3GPP TS 23.040](https://www.3gpp.org/)** — Technical realization of SMS
- **GSM 03.40** — SMS TPDU (historical; aligned with 23.040)
- **[OASIS AMQP 1.0](https://docs.oasis-open.org/amqp/core/v1.0/os/amqp-core-complete-v1.0-os.html)** — messaging bus
- **[MQTT OASIS](https://docs.oasis-open.org/mqtt/mqtt/v5.0/mqtt-v5.0.html)** — pub/sub QoS
- **[RFC 6120](https://www.rfc-editor.org/rfc/rfc6120)** / **[RFC 6121](https://www.rfc-editor.org/rfc/rfc6121)** — XMPP core / IM
- **[RFC 2104](https://www.rfc-editor.org/rfc/rfc2104)** — HMAC

Ethics: authorized lab / interop only — no spam/flood/SS7 attacks.

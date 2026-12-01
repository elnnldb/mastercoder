# Progress tracker

Mark `[x]` when green **and** you can explain without looking.

## 00 — messaging mindset
- [ ] 00-01 Store-forward vs pub/sub vs SMSC
- [ ] 00-02 Delivery semantics

## 01 — smpp pdu header
- [ ] 01-01 Parse PDU header
- [ ] 01-02 Encode PDU header

## 02 — smpp bind transmit
- [ ] 02-01 Bind transmitter fields
- [ ] 02-02 Bind response system_id

## 03 — smpp submit sm
- [ ] 03-01 Destination + short_message
- [ ] 03-02 Encode submit_sm body

## 04 — smpp deliver sm receipt
- [ ] 04-01 DLR fields
- [ ] 04-02 Receipt message parse

## 05 — smsc routing sketch
- [ ] 05-01 MSISDN prefix route
- [ ] 05-02 Longest-prefix match

## 06 — gsm 03.40 tpdu sketch
- [ ] 06-01 SMS-SUBMIT fields
- [ ] 06-02 TP-UD length / DCS

## 07 — ussd map sketch
- [ ] 07-01 Invoke/return synthetic
- [ ] 07-02 USSD string / DCS

## 08 — amqp basic publish consume
- [ ] 08-01 Routing key publish
- [ ] 08-02 Consume + ack

## 09 — mqtt pub sub qos
- [ ] 09-01 QoS 0 fire-and-forget
- [ ] 09-02 QoS 1 PUBACK gate

## 10 — xmpp stanza sketch
- [ ] 10-01 Stanza kind classify
- [ ] 10-02 Stanza attrs

## 11 — webhook signed delivery
- [ ] 11-01 HMAC header sketch
- [ ] 11-02 Retry schedule

## 12 — idempotency dedup
- [ ] 12-01 Message-id dedup
- [ ] 12-02 Expire window

## 13 — throttle credit window
- [ ] 13-01 Outstanding PDU window
- [ ] 13-02 Rate credit

## 14 — partial pdu reassembly
- [ ] 14-01 Need-more-bytes
- [ ] 14-02 Multi-chunk reassembly

## 15 — delivery conformance receipts
- [ ] 15-01 Receipt status matrix
- [ ] 15-02 Final vs intermediate

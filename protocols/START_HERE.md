# Start here

Goal: **hardcore mastery** of application protocols — framing, parsers, and
defensive authn — learn the hard way.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## Session 1

```bash
cd mastercoder/protocols
make lab ID=00-01
```

1. Skim `HARDCORE_PROGRAMMER.md`
2. Read `00-protocol-mindset/LESSON.md`
3. Study and re-type `00-01` / next lab
4. Mark `progress/TRACK.md` only when you can teach it

## Path

```
00–03   framing/FSM → HTTP/1 → HTTP/2 → WebSocket
04–07   MQTT → SIP → SSH framing → TLS records
08–11   gRPC → AMQP → CoAP → timeouts
12–15   defensive authn → goldens → partial parse → delivery
projects/  proof
```

## Next action

Open `00-protocol-mindset/lab_00_01_length_prefix_frame.c`, run `make lab ID=00-01`, blank and rebuild.

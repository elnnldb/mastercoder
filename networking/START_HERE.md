# Start here

Goal: **hardcore mastery** of networking, routing, and packet analysis — learn the hard way.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## Session 1

```bash
cd mastercoder/networking
make lab ID=00-01
```

1. Skim `HARDCORE_PROGRAMMER.md`
2. Read `00-osi-tcpip-mindset/LESSON.md`
3. Study and re-type `00-01` / next lab
4. Mark `progress/TRACK.md` only when you can teach it

## Path

```
00–03   layers → eth → IP → L4
04–08   routing → ARP/NDP → NAT/ACL → DNS → TLS hdr
09–12   pcap → filters → congestion → ECMP
13–16   XP → partial fail → defensive security → delivery
projects/  proof
```

## Next action

Open `00-osi-tcpip-mindset/lab_00_01_layer_map.c`, run `make lab ID=00-01`, blank and rebuild.

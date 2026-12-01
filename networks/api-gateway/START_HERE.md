# Start here

Goal: **hardcore mastery** of **API gateway core** — edge placement, route
match & priority, upstream LB, health/outlier, JWT authn sketch, scope/RBAC,
token-bucket rate limit, header transforms, response envelopes, timeouts/retries,
circuit breakers, CORS, versioning, access logs, plugin order, config validate,
and canary splits — learn the hard way in Rust.

Method: [LEARN_THE_HARD_WAY.md](./LEARN_THE_HARD_WAY.md)
Alignment: [HARDCORE_PROGRAMMER.md](./HARDCORE_PROGRAMMER.md)

## Scope

This track is **host-testable without Envoy/Kong/nginx**. Real proxy products
are industry references — labs focus on portable gateway **core**.

## Session 1

```bash
cd mastercoder/networks/api-gateway
make lab 00-01
# or: cargo test -p m00_gateway_mindset --lib
```

1. Skim `HARDCORE_PROGRAMMER.md`
2. Read `00-gateway-mindset/LESSON.md`
3. Study and re-type `00-01` / next lab
4. Mark `progress/TRACK.md` only when you can teach it

## Path

```
00–04   mindset → match → priority → LB → health
05–09   JWT authn → RBAC → rate limit → transform → response map
10–14   timeout/retry → breaker → CORS → version → access log
15–17   plugin order → config reload → canary split
projects/  proof
```

## Next action

Open `00-gateway-mindset/src/lab_00_01_edge_mesh_bff.rs`, run `make lab 00-01`, blank and rebuild.

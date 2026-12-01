# Standards & references — socket programming

| Module | Standard / doc | Notes |
|--------|----------------|-------|
| `00-socket-mindset` | POSIX.1 sockets API; Stevens UNP concepts | labs |
| `01-berkeley-api-map` | POSIX.1 <sys/socket.h> | labs |
| `02-sockaddr-ipv4-ipv6` | POSIX.1; RFC 3493 (getaddrinfo / IPv6 advanced API) | labs |
| `03-tcp-listen-accept` | POSIX.1 listen/accept; TCP backlog behavior | labs |
| `04-tcp-connect-client` | POSIX.1 connect | labs |
| `05-partial-read-write` | POSIX.1 read/write/recv/send; Stevens UNP | labs |
| `06-nonblocking-eagain` | POSIX.1 fcntl O_NONBLOCK | labs |
| `07-select-multiplex-sketch` | POSIX.1 select | labs |
| `08-poll-multiplex` | POSIX.1 poll | labs |
| `09-socket-options` | POSIX.1 setsockopt; TCP_NODELAY (Nagle) | labs |
| `10-udp-datagrams` | POSIX.1 UDP / SOCK_DGRAM | labs |
| `11-unix-domain-stream` | POSIX.1 AF_UNIX | labs |
| `12-graceful-shutdown` | POSIX.1 shutdown | labs |
| `13-getaddrinfo-dualstack` | POSIX.1 getaddrinfo; RFC 3493 | labs |
| `14-production-accept-caps` | Production socket server practice; fd limits | labs |
| `15-delivery-socket-gate` | Delivery readiness for socket services | labs |

Primary anchors:

- **POSIX.1-2017** sockets / poll / getaddrinfo
- **RFC 3493** — Basic Socket Interface Extensions for IPv6
- **Stevens, Fenner, Rudoff** — *Unix Network Programming* Vol. 1 (industry classic)
- Companions: `systems/sysprog` epoll, `languages/c` backpressure

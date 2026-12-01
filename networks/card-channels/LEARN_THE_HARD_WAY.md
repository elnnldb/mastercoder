# Learn the hard way

1. Treat ATR/APDU/T=1 as **parse-and-validate** — never invent bytes from a live card dump for cloning.
2. Reject truncated ATR, bad Lc, LRC fail, SWP length mismatch, SPI overrun, timing violations closed.
3. Logical channel and CLA bits are policy — out-of-range channel fails closed.
4. Capstone harness must deny empty AID SELECT and bad T=1 LRC before any “send.”

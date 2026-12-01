# Learn the hard way

1. Wipe a lab; rebuild from the failure-mode comments.
2. Prefer `Result`/`errno` maps over panic for expected faults.
3. Never put secrets in `Display` / public error bodies.
4. Cap retries; classify retryable vs fatal before looping.
5. Ship only when the delivery gate is green.

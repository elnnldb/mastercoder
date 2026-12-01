/// Lab 12-01 — Snapshot hash of view state
/// WHY: Logic snapshots catch UI-state regressions without rendering pixels.
/// WORKED EXAMPLE: same state → same digest.
/// HARD MODE: Wipe; rebuild blind.
public func snapshotDigest(_ fields: [String]) -> String {
    // Stable, simple digest for tests (not cryptographic).
    var h: UInt64 = 5381
    for f in fields {
        for b in f.utf8 {
            h = ((h << 5) &+ h) &+ UInt64(b)
        }
        h = ((h << 5) &+ h) &+ 0
    }
    return String(h, radix: 16)
}

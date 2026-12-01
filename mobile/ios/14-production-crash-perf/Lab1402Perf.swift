/// Lab 14-02 — Perf sample aggregator
/// WHY: Frame drops need p50/p95 style summaries, not averages alone.
/// WORKED EXAMPLE: p95 of sorted samples.
/// HARD MODE: Wipe; rebuild blind.
public func percentile(_ samples: [Double], p: Double) -> Double? {
    guard !samples.isEmpty else { return nil }
    let sorted = samples.sorted()
    // Nearest-rank: ceil(p/100 * n) - 1
    let rank = Int((p / 100.0 * Double(sorted.count)).rounded(.up))
    let idx = min(sorted.count - 1, max(0, rank - 1))
    return sorted[idx]
}

public struct PerfAgg {
    public var samples: [Double] = []
    public init() {}
    public mutating func record(_ ms: Double) { samples.append(ms) }
    public var p50: Double? { percentile(samples, p: 50) }
    public var p95: Double? { percentile(samples, p: 95) }
}

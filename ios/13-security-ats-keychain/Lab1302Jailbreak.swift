/// Lab 13-02 — Jailbreak signal awareness (defensive)
/// WHY: Heuristics inform risk posture; never a security boundary alone.
/// WORKED EXAMPLE: suspicious path → elevated risk score.
/// HARD MODE: Wipe; rebuild blind.
/// NOTE: Detection is advisory for fraud/risk — not DRM / anti-debug warfare.
public func jailbreakRiskScore(suspiciousPathsPresent: [String], writableSystem: Bool) -> Int {
    var score = 0
    score += min(suspiciousPathsPresent.count, 3) * 2
    if writableSystem { score += 5 }
    return min(score, 10)
}

public func riskTier(_ score: Int) -> String {
    switch score {
    case 0: return "low"
    case 1...4: return "medium"
    default: return "high"
    }
}

/// Lab 08-02 — Refresh eligibility
/// WHY: Refreshing too often drains battery and gets throttled.
/// WORKED EXAMPLE: eligible if last+minInterval <= now and powerOK.
/// HARD MODE: Wipe; rebuild blind.
public func isRefreshEligible(last: Double, now: Double, minInterval: Double, powerOK: Bool) -> Bool {
    guard powerOK else { return false }
    return now - last >= minInterval
}

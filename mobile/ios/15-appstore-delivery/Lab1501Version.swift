import Foundation
/// Lab 15-01 — Version / build compare
/// WHY: Forced update gates depend on correct ordering (1.10 > 1.9).
/// WORKED EXAMPLE: compare("1.10.0","1.9.9") == .orderedDescending
/// HARD MODE: Wipe; rebuild blind.
public func parseVersion(_ s: String) -> [Int] {
    s.split(separator: ".").map { Int($0) ?? 0 }
}

public func compareVersions(_ a: String, _ b: String) -> ComparisonResult {
    let pa = parseVersion(a), pb = parseVersion(b)
    let n = max(pa.count, pb.count)
    for i in 0..<n {
        let x = i < pa.count ? pa[i] : 0
        let y = i < pb.count ? pb[i] : 0
        if x < y { return .orderedAscending }
        if x > y { return .orderedDescending }
    }
    return .orderedSame
}

public func needsForceUpdate(current: String, minimum: String) -> Bool {
    compareVersions(current, minimum) == .orderedAscending
}

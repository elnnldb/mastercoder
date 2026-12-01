import Foundation
/// Lab 13-01 — ATS policy evaluator (defensive)
/// WHY: Cleartext HTTP fails ATS; exceptions must be intentional + reviewed.
/// WORKED EXAMPLE: https OK; http denied unless exception.
/// HARD MODE: Wipe; rebuild blind.
public struct ATSPolicy {
    public var allowArbitraryLoads: Bool
    public var exceptions: Set<String> // hostnames
    public init(allowArbitraryLoads: Bool = false, exceptions: Set<String> = []) {
        self.allowArbitraryLoads = allowArbitraryLoads
        self.exceptions = exceptions
    }
    public func allows(url: String) -> Bool {
        guard let u = URL(string: url), let scheme = u.scheme?.lowercased(), let host = u.host else {
            return false
        }
        if scheme == "https" { return true }
        if scheme == "http" {
            return allowArbitraryLoads || exceptions.contains(host)
        }
        return false
    }
}

/// Lab 01-01 — Protocol-oriented design
/// WHY: Protocols + witnesses beat deep class hierarchies for testability.
public protocol Serializer {
    func dumps(_ value: String) -> String
    func loads(_ data: String) -> String
}

public struct QuoteSerializer: Serializer {
    public init() {}
    public func dumps(_ value: String) -> String { "\"\(value)\"" }
    public func loads(_ data: String) -> String {
        var s = data
        if s.hasPrefix("\"") { s.removeFirst() }
        if s.hasSuffix("\"") { s.removeLast() }
        return s
    }
}

public func roundTrip<S: Serializer>(_ s: S, value: String) -> String {
    s.loads(s.dumps(value))
}

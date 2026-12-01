/// Lab 06-01 — Custom Sequence
public struct Countdown: Sequence {
    public let start: Int
    public init(_ start: Int) { self.start = start }
    public func makeIterator() -> AnyIterator<Int> {
        var n = start
        return AnyIterator {
            guard n > 0 else { return nil }
            defer { n -= 1 }
            return n
        }
    }
}

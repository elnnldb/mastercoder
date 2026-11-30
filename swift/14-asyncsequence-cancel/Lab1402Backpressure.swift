import Foundation

/// Lab 14-02 — AsyncSequence backpressure
///
/// Pull-driven sequence: values are produced only when `next()` is awaited.
/// A side counter tracks how many values were *produced* so tests prove
/// the producer does not run ahead of the consumer.

public final class ProduceCounter: @unchecked Sendable {
    private let lock = NSLock()
    private var _count = 0
    public init() {}
    public var count: Int {
        lock.lock(); defer { lock.unlock() }
        return _count
    }
    fileprivate func inc() {
        lock.lock(); defer { lock.unlock() }
        _count += 1
    }
}

/// Async sequence over `values` that increments `produced` only when pulled.
public struct PullSequence<Element: Sendable>: AsyncSequence, Sendable {
    public let values: [Element]
    public let produced: ProduceCounter

    public init(_ values: [Element], produced: ProduceCounter) {
        self.values = values
        self.produced = produced
    }

    public struct AsyncIterator: AsyncIteratorProtocol {
        var index = 0
        let values: [Element]
        let produced: ProduceCounter

        public mutating func next() async -> Element? {
            if Task.isCancelled { return nil }
            guard index < values.count else { return nil }
            let v = values[index]
            index += 1
            produced.inc()
            return v
        }
    }

    public func makeAsyncIterator() -> AsyncIterator {
        AsyncIterator(values: values, produced: produced)
    }
}

/// Collect at most `limit` elements; cancel stops further pulls.
public func takeFirst<S: AsyncSequence>(_ sequence: S, limit: Int) async rethrows -> [S.Element]
where S.Element: Sendable {
    var out: [S.Element] = []
    var n = 0
    for try await item in sequence {
        out.append(item)
        n += 1
        if n >= limit { break }
    }
    return out
}

/// Lab 10-02 — Partial settle
public struct Settled<T> {
    public var ok: [T]
    public var errorIndices: [Int]
}

public func settle<T, R>(_ items: [T], _ fn: (T) throws -> R) -> Settled<R> {
    var ok: [R] = []
    var errs: [Int] = []
    for (i, item) in items.enumerated() {
        do { ok.append(try fn(item)) }
        catch { errs.append(i) }
    }
    return Settled(ok: ok, errorIndices: errs)
}

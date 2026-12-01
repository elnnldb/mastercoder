/// Lab 10-01 — Bounded retry
public func retry<T>(attempts: Int, _ body: () throws -> T) throws -> T {
    var last: Error?
    for i in 0..<attempts {
        do { return try body() }
        catch {
            last = error
            if i == attempts - 1 { break }
        }
    }
    throw last!
}

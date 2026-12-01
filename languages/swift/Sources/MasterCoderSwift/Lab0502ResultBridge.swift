/// Lab 05-02 — Result ↔ throws bridge
public func resultOf<T>(_ body: () throws -> T) -> Result<T, Error> {
    Result { try body() }
}

public func getOrThrow<T>(_ r: Result<T, Error>) throws -> T {
    try r.get()
}

/// Lab 13-02 — Deprecation shims
@available(*, deprecated, message: "use newName")
public func oldName(_ x: Int) -> Int { newName(x) }

public func newName(_ x: Int) -> Int { x + 1 }

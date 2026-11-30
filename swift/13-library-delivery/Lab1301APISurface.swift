/// Lab 13-01 — Public API surface
public func publicNames(_ names: [String]) -> [String] {
    names.filter { !$0.hasPrefix("_") }.sorted()
}

public func ensureAPI(actual: [String], allowed: Set<String>) -> [String] {
    publicNames(actual).filter { !allowed.contains($0) }
}

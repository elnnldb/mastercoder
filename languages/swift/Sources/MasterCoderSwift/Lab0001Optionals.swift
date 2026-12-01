/// Lab 00-01 — Optionals
/// WHY: Optional misuse crashes production. map/flatMap/?? are the tools.
/// WORKED EXAMPLE: parsePositive("3")=3; nil on bad; displayName.
/// HARD MODE: Wipe; rebuild blind.
public func parsePositive(_ text: String) -> Int? {
    guard let n = Int(text), n > 0 else { return nil }
    return n
}

public func displayName(_ name: String?) -> String {
    name?.trimmingCharacters(in: .whitespaces).nilIfEmpty ?? "anonymous"
}

private extension String {
    var nilIfEmpty: String? { isEmpty ? nil : self }
}

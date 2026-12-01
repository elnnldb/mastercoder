/// Lab 12-02 — Golden string assert
/// WHY: Formatters drift silently; goldens lock expected text.
/// WORKED EXAMPLE: formatPrice(1099,"USD") matches golden.
/// HARD MODE: Wipe; rebuild blind.
public func formatPrice(cents: Int, currency: String) -> String {
    let major = cents / 100
    let minor = abs(cents % 100)
    return "\(currency) \(major).\(String(format: "%02d", minor))"
}

public func assertGolden(_ actual: String, _ expected: String) -> Bool {
    actual == expected
}

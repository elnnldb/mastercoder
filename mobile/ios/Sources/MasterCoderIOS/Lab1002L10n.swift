/// Lab 10-02 — L10n catalog
/// WHY: Hardcoded strings break localization and plural rules.
/// WORKED EXAMPLE: t("hello", "es") → "Hola"
/// HARD MODE: Wipe; rebuild blind.
public struct L10nCatalog {
    public var tables: [String: [String: String]]
    public init(tables: [String: [String: String]]) { self.tables = tables }
    public func t(_ key: String, locale: String, fallback: String = "en") -> String {
        if let v = tables[locale]?[key] { return v }
        return tables[fallback]?[key] ?? key
    }
}

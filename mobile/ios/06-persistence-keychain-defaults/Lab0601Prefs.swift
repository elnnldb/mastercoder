/// Lab 06-01 — Preferences store protocol + fake
/// WHY: UserDefaults is fine for prefs; fake it in unit tests.
/// WORKED EXAMPLE: set/get string round-trip.
/// HARD MODE: Wipe; rebuild blind.
public protocol PreferencesStore {
    func set(_ value: String, forKey key: String)
    func string(forKey key: String) -> String?
    func remove(_ key: String)
}

public final class InMemoryPreferences: PreferencesStore {
    private var map: [String: String] = [:]
    public init() {}
    public func set(_ value: String, forKey key: String) { map[key] = value }
    public func string(forKey key: String) -> String? { map[key] }
    public func remove(_ key: String) { map.removeValue(forKey: key) }
}

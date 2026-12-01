/// Lab 00-02 — Entitlement capability model
/// WHY: Missing capabilities crash at runtime (push, keychain access groups).
/// WORKED EXAMPLE: has(.pushNotifications) after grant.
/// HARD MODE: Wipe; rebuild blind.
public enum Capability: String, Hashable {
    case pushNotifications, associatedDomains, keychainSharing, appGroups
}

public struct EntitlementSet {
    private var caps: Set<Capability>
    public init(_ caps: Set<Capability> = []) { self.caps = caps }
    public mutating func grant(_ c: Capability) { caps.insert(c) }
    public func has(_ c: Capability) -> Bool { caps.contains(c) }
    public func require(_ c: Capability) throws {
        guard has(c) else { throw EntitlementError.missing(c) }
    }
}

public enum EntitlementError: Error, Equatable {
    case missing(Capability)
}

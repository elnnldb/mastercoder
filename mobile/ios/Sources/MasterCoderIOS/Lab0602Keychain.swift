import Foundation
/// Lab 06-02 — Keychain protocol + fake
/// WHY: Real Keychain needs entitlements; tests use an in-memory vault.
/// WORKED EXAMPLE: save/load/delete token; duplicate save throws.
/// HARD MODE: Wipe; rebuild blind.
///
/// Production adapter wraps SecItemAdd/CopyMatching/Delete.
/// Never put secrets in UserDefaults — that is the point of this seam.

public protocol KeychainStore {
    func save(account: String, data: Data) throws
    func load(account: String) throws -> Data?
    func delete(account: String) throws
}

public enum KeychainError: Error, Equatable {
    case duplicate
    case notFound
}

public final class FakeKeychain: KeychainStore {
    private var vault: [String: Data] = [:]
    public init() {}

    public func save(account: String, data: Data) throws {
        if vault[account] != nil { throw KeychainError.duplicate }
        vault[account] = data
    }

    public func load(account: String) throws -> Data? {
        vault[account]
    }

    public func delete(account: String) throws {
        guard vault.removeValue(forKey: account) != nil else {
            throw KeychainError.notFound
        }
    }

    /// Upsert helper — production often uses SecItemUpdate then Add.
    public func upsert(account: String, data: Data) throws {
        if vault[account] != nil {
            vault[account] = data
        } else {
            try save(account: account, data: data)
        }
    }
}

import Foundation
/// Lab 11-01 — MVVM ViewModel
/// WHY: Views should not own networking or persistence.
/// WORKED EXAMPLE: load success sets items; failure sets error.
/// HARD MODE: Wipe; rebuild blind.
public protocol ItemRepository {
    func fetch() throws -> [String]
}

public final class ItemListViewModel {
    public private(set) var items: [String] = []
    public private(set) var error: String?
    public private(set) var loading = false
    private let repo: ItemRepository
    public init(repo: ItemRepository) { self.repo = repo }
    public func load() {
        loading = true
        error = nil
        defer { loading = false }
        do { items = try repo.fetch() }
        catch { self.error = "failed" }
    }
}

public struct FakeItemRepo: ItemRepository {
    public var result: Result<[String], Error>
    public init(result: Result<[String], Error>) { self.result = result }
    public func fetch() throws -> [String] { try result.get() }
}

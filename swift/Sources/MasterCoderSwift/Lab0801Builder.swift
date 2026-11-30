/// Lab 08-01 — Builder
public struct Query: Equatable {
    public let table: String
    public let columns: [String]
    public let limit: Int?
    public func sql() -> String {
        var q = "SELECT \(columns.joined(separator: ", ")) FROM \(table)"
        if let limit { q += " LIMIT \(limit)" }
        return q
    }
}

public final class QueryBuilder {
    private var table: String?
    private var columns: [String] = ["*"]
    private var limit: Int?
    public init() {}
    @discardableResult public func table(_ name: String) -> QueryBuilder { self.table = name; return self }
    @discardableResult public func select(_ cols: String...) -> QueryBuilder { self.columns = cols; return self }
    @discardableResult public func limit(_ n: Int) -> QueryBuilder { self.limit = n; return self }
    public func build() throws -> Query {
        guard let table else { throw MathError.divideByZero }
        return Query(table: table, columns: columns, limit: limit)
    }
}

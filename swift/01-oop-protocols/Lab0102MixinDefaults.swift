/// Lab 01-02 — Protocol extensions as mixins
/// WHY: Default implementations share behavior without inheritance trees.
public protocol Identified {
    var id: String { get }
}

public extension Identified {
    var tag: String { "#\(id)" }
}

public struct User: Identified {
    public let id: String
    public let name: String
    public init(id: String, name: String) { self.id = id; self.name = name }
}

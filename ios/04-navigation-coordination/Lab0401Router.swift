/// Lab 04-01 — Router stack
/// WHY: Coordinated navigation prevents orphan screens and back-stack bugs.
/// WORKED EXAMPLE: push/popTo root.
/// HARD MODE: Wipe; rebuild blind.
public struct Router {
    public private(set) var path: [String]
    public init(root: String = "home") { path = [root] }
    public mutating func push(_ route: String) { path.append(route) }
    public mutating func pop() { if path.count > 1 { path.removeLast() } }
    public mutating func popToRoot() { path = [path[0]] }
    public var current: String { path.last! }
}

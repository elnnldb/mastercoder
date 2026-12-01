/// Lab 04-01 — weak break cycles
public class Node {
    public var name: String
    public var next: Node?
    public weak var parent: Node?
    public init(_ name: String) { self.name = name }
}

public func linkedPair() -> (Node, Node) {
    let a = Node("a")
    let b = Node("b")
    a.next = b
    b.parent = a
    return (a, b)
}

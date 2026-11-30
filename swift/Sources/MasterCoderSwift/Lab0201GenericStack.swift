/// Lab 02-01 — Generic Stack
public struct Stack<Element> {
    private var items: [Element] = []
    public init() {}
    public mutating func push(_ x: Element) { items.append(x) }
    public mutating func pop() -> Element? { items.popLast() }
    public var count: Int { items.count }
}

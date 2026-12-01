/// Lab 02-02 — Associated types
public protocol Container {
    associatedtype Item
    mutating func append(_ item: Item)
    var count: Int { get }
    subscript(i: Int) -> Item { get }
}

public struct IntBag: Container {
    private var storage: [Int] = []
    public init() {}
    public mutating func append(_ item: Int) { storage.append(item) }
    public var count: Int { storage.count }
    public subscript(i: Int) -> Int { storage[i] }
}

/// Lab 04-02 — value vs reference semantics
public struct PointValue: Equatable {
    public var x: Int
    public var y: Int
    public init(_ x: Int, _ y: Int) { self.x = x; self.y = y }
}

public final class PointRef: Equatable {
    public var x: Int
    public var y: Int
    public init(_ x: Int, _ y: Int) { self.x = x; self.y = y }
    public static func == (l: PointRef, r: PointRef) -> Bool { l.x == r.x && l.y == r.y }
}

public func bumpValue(_ p: PointValue) -> PointValue {
    var q = p; q.x += 1; return q
}

public func bumpRef(_ p: PointRef) {
    p.x += 1
}

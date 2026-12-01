/// Lab 14-01 — Breadcrumb ring buffer
/// WHY: Last N actions explain crashes without shipping full logs.
/// WORKED EXAMPLE: capacity 3 drops oldest.
/// HARD MODE: Wipe; rebuild blind.
public struct BreadcrumbRing {
    private var buf: [String]
    private let capacity: Int
    public init(capacity: Int) {
        self.capacity = max(1, capacity)
        self.buf = []
    }
    public mutating func add(_ event: String) {
        buf.append(event)
        if buf.count > capacity { buf.removeFirst(buf.count - capacity) }
    }
    public var events: [String] { buf }
}

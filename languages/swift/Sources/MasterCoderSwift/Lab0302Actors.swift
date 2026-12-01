/// Lab 03-02 — Actor isolation
public actor Counter {
    private var value = 0
    public init() {}
    public func incr() { value += 1 }
    public func get() -> Int { value }
}

public func hammer(threads: Int = 8, per: Int = 100) async -> Int {
    let c = Counter()
    await withTaskGroup(of: Void.self) { group in
        for _ in 0..<threads {
            group.addTask {
                for _ in 0..<per { await c.incr() }
            }
        }
    }
    return await c.get()
}

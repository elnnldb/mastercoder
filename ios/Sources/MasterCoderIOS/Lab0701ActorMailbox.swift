/// Lab 07-01 — Actor mailbox
/// WHY: Shared mutable counters race without isolation.
/// WORKED EXAMPLE: concurrent increments settle to N.
/// HARD MODE: Wipe; rebuild blind.
///
/// Actors serialize access through a mailbox. Prefer actors over locks for
/// app-level shared state (session cache, token store).

public actor CounterActor {
    private var value = 0
    public init() {}
    public func inc() { value += 1 }
    public func add(_ n: Int) { value += n }
    public func reset() { value = 0 }
    public func get() -> Int { value }
}

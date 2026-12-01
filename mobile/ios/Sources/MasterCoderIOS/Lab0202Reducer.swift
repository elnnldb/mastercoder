/// Lab 02-02 — Reducer / binding sketch
/// WHY: Unidirectional reducers keep state transitions auditable.
/// WORKED EXAMPLE: reduce(.add(2)) on 1 → 3; derived isEven.
/// HARD MODE: Wipe; rebuild blind.
public struct CounterState: Equatable {
    public var value: Int
    public init(value: Int = 0) { self.value = value }
    public var isEven: Bool { value % 2 == 0 }
}

public enum CounterAction { case add(Int), set(Int) }

public func reduce(_ state: CounterState, _ action: CounterAction) -> CounterState {
    var s = state
    switch action {
    case .add(let n): s.value += n
    case .set(let n): s.value = n
    }
    return s
}

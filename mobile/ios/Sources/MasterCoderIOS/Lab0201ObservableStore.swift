/// Lab 02-01 — Observable store (pure)
/// WHY: SwiftUI @Observable UI wiring is thin; logic must be host-testable.
/// WORKED EXAMPLE: send(.inc) bumps count.
/// HARD MODE: Wipe; rebuild blind.
/// UI wiring (SwiftUI): bind store.count to Text — device only.
public enum CounterIntent { case inc, dec, reset }

public final class CounterStore {
    public private(set) var count: Int
    public init(count: Int = 0) { self.count = count }
    public func send(_ intent: CounterIntent) {
        switch intent {
        case .inc: count += 1
        case .dec: count -= 1
        case .reset: count = 0
        }
    }
}

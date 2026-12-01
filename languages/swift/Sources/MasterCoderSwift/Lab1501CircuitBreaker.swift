/// Lab 15-01 — Circuit breaker
///
/// Trip open after `failureThreshold` consecutive failures.
/// While open, fail fast until `cooldown` elapses, then one half-open trial.

public enum CircuitState: Equatable {
    case closed
    case open
    case halfOpen
}

public enum CircuitError: Error, Equatable {
    case open
}

public final class CircuitBreaker {
    public let failureThreshold: Int
    public let cooldown: Duration
    private var failures = 0
    private var state: CircuitState = .closed
    private var openedAt: ContinuousClock.Instant?
    private let clock: ContinuousClock

    public init(failureThreshold: Int, cooldown: Duration, clock: ContinuousClock = ContinuousClock()) {
        self.failureThreshold = failureThreshold
        self.cooldown = cooldown
        self.clock = clock
    }

    public var currentState: CircuitState {
        refresh()
        return state
    }

    private func refresh() {
        guard state == .open, let openedAt else { return }
        if clock.now - openedAt >= cooldown {
            state = .halfOpen
        }
    }

    public func run<T>(_ body: () throws -> T) throws -> T {
        refresh()
        switch state {
        case .open:
            throw CircuitError.open
        case .closed, .halfOpen:
            do {
                let v = try body()
                onSuccess()
                return v
            } catch {
                onFailure()
                throw error
            }
        }
    }

    private func onSuccess() {
        failures = 0
        state = .closed
        openedAt = nil
    }

    private func onFailure() {
        failures += 1
        if state == .halfOpen || failures >= failureThreshold {
            state = .open
            openedAt = clock.now
            failures = 0
        }
    }
}

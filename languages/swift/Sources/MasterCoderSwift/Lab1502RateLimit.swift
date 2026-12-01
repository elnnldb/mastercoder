/// Lab 15-02 — Fixed-window rate limit
///
/// Allow at most `limit` permits per `window`. Inject `now` for tests.

public struct RateLimitDecision: Equatable {
    public let allowed: Bool
    public let remaining: Int
}

public final class RateLimiter {
    public let limit: Int
    public let windowSeconds: Int
    private var windowStart: Int
    private var used = 0
    private let now: () -> Int

    public init(limit: Int, windowSeconds: Int, now: @escaping () -> Int) {
        self.limit = limit
        self.windowSeconds = windowSeconds
        self.now = now
        self.windowStart = now()
    }

    private func rollWindow() {
        let t = now()
        if t - windowStart >= windowSeconds {
            windowStart = t
            used = 0
        }
    }

    /// Try to take one permit.
    @discardableResult
    public func tryAcquire() -> RateLimitDecision {
        rollWindow()
        if used >= limit {
            return RateLimitDecision(allowed: false, remaining: 0)
        }
        used += 1
        return RateLimitDecision(allowed: true, remaining: limit - used)
    }
}

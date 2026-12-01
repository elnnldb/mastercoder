import XCTest
@testable import MasterCoderSwift

final class Lab1502RateLimitTests: XCTestCase {
    func testAllowsUpToLimit() {
        var t = 100
        let rl = RateLimiter(limit: 2, windowSeconds: 10, now: { t })
        XCTAssertEqual(rl.tryAcquire(), RateLimitDecision(allowed: true, remaining: 1))
        XCTAssertEqual(rl.tryAcquire(), RateLimitDecision(allowed: true, remaining: 0))
        XCTAssertEqual(rl.tryAcquire(), RateLimitDecision(allowed: false, remaining: 0))
        t = 110
        XCTAssertEqual(rl.tryAcquire(), RateLimitDecision(allowed: true, remaining: 1))
    }
}

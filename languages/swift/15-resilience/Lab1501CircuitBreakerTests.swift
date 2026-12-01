import XCTest
@testable import MasterCoderSwift

final class Lab1501CircuitBreakerTests: XCTestCase {
    func testTripsOpenThenFailFast() {
        let cb = CircuitBreaker(failureThreshold: 2, cooldown: .seconds(60))
        XCTAssertEqual(cb.currentState, .closed)
        XCTAssertThrowsError(try cb.run { throw MathError.divideByZero })
        XCTAssertThrowsError(try cb.run { throw MathError.divideByZero })
        XCTAssertEqual(cb.currentState, .open)
        XCTAssertThrowsError(try cb.run { 1 }) { err in
            XCTAssertEqual(err as? CircuitError, .open)
        }
    }

    func testSuccessResets() throws {
        let cb = CircuitBreaker(failureThreshold: 3, cooldown: .seconds(60))
        XCTAssertThrowsError(try cb.run { throw MathError.divideByZero })
        let v = try cb.run { 42 }
        XCTAssertEqual(v, 42)
        XCTAssertEqual(cb.currentState, .closed)
    }
}

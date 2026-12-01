import XCTest
@testable import MasterCoderSwift

final class Lab1001RetryTests: XCTestCase {
    func testRetry() throws {
        var n = 0
        let v = try retry(attempts: 3) {
            n += 1
            if n < 3 { throw MathError.divideByZero }
            return "ok"
        }
        XCTAssertEqual(v, "ok")
    }
}

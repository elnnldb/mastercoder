import XCTest
@testable import MasterCoderSwift

final class Lab1002PartialSettleTests: XCTestCase {
    func testSettle() {
        let s = settle([1, 0, 2]) { (x: Int) -> Int in
            if x == 0 { throw MathError.divideByZero }
            return x * 10
        }
        XCTAssertEqual(s.ok, [10, 20])
        XCTAssertEqual(s.errorIndices, [1])
    }
}

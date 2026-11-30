import XCTest
@testable import MasterCoderSwift

final class Lab0002ResultTypeTests: XCTestCase {
    func testDivide() {
        XCTAssertEqual(divide(10, by: 2), .success(5))
        XCTAssertEqual(divide(1, by: 0), .failure(.divideByZero))
    }
    func testFlatMapChain() {
        let r = divide(10, by: 2).flatMap(doublePositive)
        XCTAssertEqual(r, .success(10))
    }
}

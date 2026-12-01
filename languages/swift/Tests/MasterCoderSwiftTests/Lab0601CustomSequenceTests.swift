import XCTest
@testable import MasterCoderSwift

final class Lab0601CustomSequenceTests: XCTestCase {
    func testCountdown() {
        XCTAssertEqual(Array(Countdown(3)), [3, 2, 1])
        XCTAssertEqual(Array(Countdown(3)), [3, 2, 1]) // reusable
    }
}

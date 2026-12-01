import XCTest
@testable import MasterCoderIOS

final class Lab0702TaskCancelTests: XCTestCase {
    func testCancel() {
        let full = cancellableSum(upTo: 10) { false }
        XCTAssertEqual(full, 55)
        var calls = 0
        let partial = cancellableSum(upTo: 100) {
            calls += 1
            return calls > 3  // cancel after 3 numbers summed
        }
        XCTAssertEqual(partial, 6) // 1+2+3
    }
}

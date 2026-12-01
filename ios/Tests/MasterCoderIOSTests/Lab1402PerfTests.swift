import XCTest
@testable import MasterCoderIOS

final class Lab1402PerfTests: XCTestCase {
    func testAgg() {
        var a = PerfAgg()
        [10.0, 20, 30, 40, 100].forEach { a.record($0) }
        XCTAssertEqual(a.p50!, 30, accuracy: 0.01)
        XCTAssertEqual(a.p95!, 100, accuracy: 0.01)
    }
}

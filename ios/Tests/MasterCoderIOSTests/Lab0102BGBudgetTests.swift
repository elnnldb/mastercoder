import XCTest
@testable import MasterCoderIOS

final class Lab0102BGBudgetTests: XCTestCase {
    func testBudget() {
        var b = BackgroundBudget(seconds: 5)
        XCTAssertTrue(b.beginTask())
        b.tick(3)
        XCTAssertEqual(b.remaining, 2, accuracy: 0.001)
        b.tick(3)
        XCTAssertTrue(b.expired)
        XCTAssertFalse(b.beginTask())
        b.endTask()
        XCTAssertEqual(b.activeTasks, 0)
    }
}

import XCTest
@testable import MasterCoderIOS

final class Lab0802RefreshEligTests: XCTestCase {
    func testElig() {
        XCTAssertTrue(isRefreshEligible(last: 0, now: 100, minInterval: 60, powerOK: true))
        XCTAssertFalse(isRefreshEligible(last: 0, now: 30, minInterval: 60, powerOK: true))
        XCTAssertFalse(isRefreshEligible(last: 0, now: 100, minInterval: 60, powerOK: false))
    }
}

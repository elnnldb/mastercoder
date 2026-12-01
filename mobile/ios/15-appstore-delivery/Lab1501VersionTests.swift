import XCTest
@testable import MasterCoderIOS

final class Lab1501VersionTests: XCTestCase {
    func testCompare() {
        XCTAssertEqual(compareVersions("1.10.0", "1.9.9"), .orderedDescending)
        XCTAssertTrue(needsForceUpdate(current: "1.0.0", minimum: "1.1.0"))
        XCTAssertFalse(needsForceUpdate(current: "2.0", minimum: "1.9"))
    }
}

import XCTest
@testable import MasterCoderIOS

final class Lab1201SnapHashTests: XCTestCase {
    func testDigest() {
        let a = snapshotDigest(["title:Hi", "count:2"])
        let b = snapshotDigest(["title:Hi", "count:2"])
        let c = snapshotDigest(["title:Hi", "count:3"])
        XCTAssertEqual(a, b)
        XCTAssertNotEqual(a, c)
    }
}

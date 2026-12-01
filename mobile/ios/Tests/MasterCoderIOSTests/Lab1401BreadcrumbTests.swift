import XCTest
@testable import MasterCoderIOS

final class Lab1401BreadcrumbTests: XCTestCase {
    func testRing() {
        var r = BreadcrumbRing(capacity: 3)
        r.add("a"); r.add("b"); r.add("c"); r.add("d")
        XCTAssertEqual(r.events, ["b", "c", "d"])
    }
}

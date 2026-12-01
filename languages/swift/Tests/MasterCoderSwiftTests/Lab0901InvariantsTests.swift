import XCTest
@testable import MasterCoderSwift

final class Lab0901InvariantsTests: XCTestCase {
    func testIdempotent() {
        let p = normalizePath("/a/./b/../c")
        XCTAssertEqual(p, "/a/c")
        XCTAssertEqual(normalizePath(p), p)
    }
}

import XCTest
@testable import MasterCoderSwift

final class Lab1301APISurfaceTests: XCTestCase {
    func testSurface() {
        XCTAssertEqual(publicNames(["foo", "_bar", "baz"]), ["baz", "foo"])
        XCTAssertEqual(ensureAPI(actual: ["foo", "baz"], allowed: ["foo"]), ["baz"])
    }
}

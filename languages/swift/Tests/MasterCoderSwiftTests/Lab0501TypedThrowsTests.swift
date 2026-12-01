import XCTest
@testable import MasterCoderSwift

final class Lab0501TypedThrowsTests: XCTestCase {
    func testParse() throws {
        XCTAssertEqual(try parseU8("42"), 42)
        XCTAssertThrowsError(try parseU8("x"))
        XCTAssertThrowsError(try parseU8("300"))
    }
}

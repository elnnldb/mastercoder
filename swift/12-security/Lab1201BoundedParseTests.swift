import XCTest
@testable import MasterCoderSwift

final class Lab1201BoundedParseTests: XCTestCase {
    func testParse() throws {
        XCTAssertEqual(try parseKV("a=1&b=2"), ["a": "1", "b": "2"])
        XCTAssertThrowsError(try parseKV(String(repeating: "x", count: 300)))
    }
}

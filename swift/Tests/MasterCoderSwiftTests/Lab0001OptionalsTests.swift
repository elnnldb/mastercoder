import XCTest
@testable import MasterCoderSwift

final class Lab0001OptionalsTests: XCTestCase {
    func testParsePositive() {
        XCTAssertEqual(parsePositive("3"), 3)
        XCTAssertNil(parsePositive("-1"))
        XCTAssertNil(parsePositive("x"))
    }
    func testDisplayName() {
        XCTAssertEqual(displayName("  Ada  "), "Ada")
        XCTAssertEqual(displayName("   "), "anonymous")
        XCTAssertEqual(displayName(nil), "anonymous")
    }
}

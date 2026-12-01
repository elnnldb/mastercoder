import XCTest
@testable import MasterCoderSwift

final class Lab1302DeprecationTests: XCTestCase {
    func testCompat() {
        XCTAssertEqual(newName(1), 2)
        XCTAssertEqual(oldName(1), 2)
    }
}

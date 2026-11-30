import XCTest
@testable import MasterCoderSwift

final class Lab1101SemverTests: XCTestCase {
    func testSemver() {
        let v = parseVersion("1.2.3")!
        XCTAssertEqual(v.bumpMinor().description, "1.3.0")
        XCTAssertNil(parseVersion("1.2"))
    }
}

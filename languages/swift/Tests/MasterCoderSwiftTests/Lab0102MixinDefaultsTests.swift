import XCTest
@testable import MasterCoderSwift

final class Lab0102MixinDefaultsTests: XCTestCase {
    func testTag() {
        XCTAssertEqual(User(id: "1", name: "Ada").tag, "#1")
    }
}

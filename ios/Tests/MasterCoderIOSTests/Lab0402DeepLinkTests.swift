import XCTest
@testable import MasterCoderIOS

final class Lab0402DeepLinkTests: XCTestCase {
    func testParse() {
        XCTAssertEqual(parseDeepLink("myapp://home"), .home)
        XCTAssertEqual(parseDeepLink("myapp://settings"), .settings)
        XCTAssertEqual(parseDeepLink("myapp://item/7"), .item(7))
        XCTAssertEqual(parseDeepLink("https://evil"), .unknown)
    }
}

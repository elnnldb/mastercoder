import XCTest
@testable import MasterCoderIOS

final class Lab0901APSPayloadTests: XCTestCase {
    func testParse() {
        let p = parseAPS([
            "aps": ["alert": "Hi", "badge": 2],
            "type": "item",
            "itemId": "9",
        ])
        XCTAssertEqual(p.alert, "Hi")
        XCTAssertEqual(p.badge, 2)
        XCTAssertEqual(p.type, "item")
        XCTAssertEqual(p.itemId, "9")
    }
}

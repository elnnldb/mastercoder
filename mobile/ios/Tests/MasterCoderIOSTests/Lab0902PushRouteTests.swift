import XCTest
@testable import MasterCoderIOS

final class Lab0902PushRouteTests: XCTestCase {
    func testRoute() {
        XCTAssertEqual(routePush(PushPayload(alert: nil, badge: nil, type: "item", itemId: "1")), .item("1"))
        XCTAssertEqual(routePush(PushPayload(alert: nil, badge: nil, type: "item", itemId: nil)), .inbox)
        XCTAssertEqual(routePush(PushPayload(alert: nil, badge: nil, type: "settings", itemId: nil)), .settings)
        XCTAssertEqual(routePush(PushPayload(alert: nil, badge: nil, type: nil, itemId: nil)), .inbox)
    }
}

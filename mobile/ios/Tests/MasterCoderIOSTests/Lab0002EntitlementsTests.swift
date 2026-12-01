import XCTest
@testable import MasterCoderIOS

final class Lab0002EntitlementsTests: XCTestCase {
    func testGrantRequire() throws {
        var e = EntitlementSet()
        XCTAssertFalse(e.has(.pushNotifications))
        e.grant(.pushNotifications)
        try e.require(.pushNotifications)
        XCTAssertThrowsError(try e.require(.appGroups))
    }
}

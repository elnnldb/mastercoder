import XCTest
@testable import MasterCoderIOS

final class Lab1502PrivacyTFTests: XCTestCase {
    func testMeta() {
        let m = ReleaseMeta(
            privacy: [DataTypeUse(dataType: "location", purpose: "app_functionality", linkedToIdentity: false)],
            stage: .externalTesting
        )
        XCTAssertTrue(m.collectsLocation)
        XCTAssertEqual(m.stage, .externalTesting)
    }
}

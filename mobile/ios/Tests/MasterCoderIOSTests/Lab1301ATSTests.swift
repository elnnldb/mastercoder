import XCTest
@testable import MasterCoderIOS

final class Lab1301ATSTests: XCTestCase {
    func testATS() {
        let p = ATSPolicy(exceptions: ["localhost"])
        XCTAssertTrue(p.allows(url: "https://api.example.com"))
        XCTAssertFalse(p.allows(url: "http://api.example.com"))
        XCTAssertTrue(p.allows(url: "http://localhost/x"))
    }
}

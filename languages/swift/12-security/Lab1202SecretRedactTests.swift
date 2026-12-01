import XCTest
@testable import MasterCoderSwift

final class Lab1202SecretRedactTests: XCTestCase {
    func testRedact() {
        let got = redact(["user": "a", "password": "secret", "nested": ["token": "t"]])
        XCTAssertEqual(got["password"] as? String, "***")
        XCTAssertEqual((got["nested"] as? [String: Any])?["token"] as? String, "***")
    }
}

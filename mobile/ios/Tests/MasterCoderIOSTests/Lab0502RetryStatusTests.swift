import XCTest
@testable import MasterCoderIOS

final class Lab0502RetryStatusTests: XCTestCase {
    func testMapRetry() {
        XCTAssertEqual(mapStatus(404), .notFound)
        XCTAssertEqual(mapStatus(503), .server)
        XCTAssertTrue(shouldRetry(503, attempt: 0))
        XCTAssertFalse(shouldRetry(404, attempt: 0))
        XCTAssertFalse(shouldRetry(503, attempt: 3))
    }
}

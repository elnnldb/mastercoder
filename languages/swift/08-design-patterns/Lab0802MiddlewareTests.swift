import XCTest
@testable import MasterCoderSwift

final class Lab0802MiddlewareTests: XCTestCase {
    func testMW() {
        let h = applyMiddleware(echoHandler, addRequestID)
        var req = ["body": "hi"]
        XCTAssertEqual(h(&req)["request_id"], "req-1")
    }
}

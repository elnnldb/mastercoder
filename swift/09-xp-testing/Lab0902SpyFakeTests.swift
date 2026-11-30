import XCTest
@testable import MasterCoderSwift

final class Lab0902SpyFakeTests: XCTestCase {
    func testSpy() {
        var svc = UserService(notifier: SpyNotifier())
        svc.welcome(userId: "u1", name: "Ada")
        XCTAssertEqual(svc.notifier.calls.first?.0, "u1")
        XCTAssertEqual(svc.notifier.calls.first?.1, "Welcome Ada")
    }
}

import XCTest
@testable import MasterCoderIOS

final class Lab0301CoordinatorTests: XCTestCase {
    func testNav() {
        let c = AppCoordinator()
        c.start()
        c.showDetail(id: "42")
        XCTAssertEqual(c.stack, [.list, .detail("42")])
        c.pop()
        XCTAssertEqual(c.stack, [.list])
    }
}

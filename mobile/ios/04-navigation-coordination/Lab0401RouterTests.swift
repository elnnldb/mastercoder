import XCTest
@testable import MasterCoderIOS

final class Lab0401RouterTests: XCTestCase {
    func testStack() {
        var r = Router()
        r.push("a"); r.push("b")
        XCTAssertEqual(r.current, "b")
        r.pop()
        XCTAssertEqual(r.current, "a")
        r.popToRoot()
        XCTAssertEqual(r.path, ["home"])
    }
}

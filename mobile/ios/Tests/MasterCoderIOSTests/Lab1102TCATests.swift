import XCTest
@testable import MasterCoderIOS

final class Lab1102TCATests: XCTestCase {
    func testReducer() {
        var s = ListState()
        XCTAssertEqual(listReduce(&s, .refresh), .fetch)
        XCTAssertTrue(s.loading)
        _ = listReduce(&s, .loaded(["x"]))
        XCTAssertEqual(s.items, ["x"])
        XCTAssertFalse(s.loading)
    }
}

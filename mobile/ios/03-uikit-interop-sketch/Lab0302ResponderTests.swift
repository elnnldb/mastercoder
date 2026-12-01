import XCTest
@testable import MasterCoderIOS

final class Lab0302ResponderTests: XCTestCase {
    func testBubble() {
        let parent = ChainNode(accepts: ["save"])
        let child = ChainNode(accepts: ["tap"], next: parent)
        XCTAssertTrue(child.handle("tap"))
        XCTAssertEqual(child.handled, ["tap"])
        XCTAssertTrue(child.handle("save"))
        XCTAssertEqual(parent.handled, ["save"])
        XCTAssertFalse(child.handle("noop"))
    }
}

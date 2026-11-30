import XCTest
@testable import MasterCoderSwift

final class Lab0401RetainCycleTests: XCTestCase {
    func testWeakParent() {
        var a: Node? = Node("a")
        var b: Node? = Node("b")
        a!.next = b
        b!.parent = a
        weak var parentRef = a
        a = nil
        b = nil
        XCTAssertNil(parentRef)
    }
}

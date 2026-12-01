import XCTest
@testable import MasterCoderSwift

final class Lab0201GenericStackTests: XCTestCase {
    func testStack() {
        var s = Stack<Int>()
        s.push(1); s.push(2)
        XCTAssertEqual(s.pop(), 2)
        XCTAssertEqual(s.count, 1)
    }
}

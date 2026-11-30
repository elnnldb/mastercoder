import XCTest
@testable import MasterCoderSwift

final class Lab0202AssociatedTypesTests: XCTestCase {
    func testBag() {
        var b = IntBag()
        b.append(7)
        XCTAssertEqual(b.count, 1)
        XCTAssertEqual(b[0], 7)
    }
}

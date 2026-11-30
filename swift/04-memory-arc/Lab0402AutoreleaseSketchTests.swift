import XCTest
@testable import MasterCoderSwift

final class Lab0402AutoreleaseSketchTests: XCTestCase {
    func testValueCopy() {
        let p = PointValue(1, 2)
        XCTAssertEqual(bumpValue(p).x, 2)
        XCTAssertEqual(p.x, 1)
    }
    func testRefShare() {
        let p = PointRef(1, 2)
        bumpRef(p)
        XCTAssertEqual(p.x, 2)
    }
}

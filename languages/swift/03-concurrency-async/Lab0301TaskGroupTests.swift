import XCTest
@testable import MasterCoderSwift

final class Lab0301TaskGroupTests: XCTestCase {
    func testRunAll() async {
        let got = await runAll(["b", "a"])
        XCTAssertEqual(got, ["a", "b"])
    }
    func testSettle() async {
        let s = await runSettle([true, false, true])
        XCTAssertEqual(s.ok, 2)
        XCTAssertEqual(s.err, 1)
    }
}

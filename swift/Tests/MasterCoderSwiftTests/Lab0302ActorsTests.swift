import XCTest
@testable import MasterCoderSwift

final class Lab0302ActorsTests: XCTestCase {
    func testHammer() async {
        let n = await hammer(threads: 4, per: 250)
        XCTAssertEqual(n, 1000)
    }
}

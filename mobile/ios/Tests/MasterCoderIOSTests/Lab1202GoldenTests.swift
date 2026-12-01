import XCTest
@testable import MasterCoderIOS

final class Lab1202GoldenTests: XCTestCase {
    func testGolden() {
        let s = formatPrice(cents: 1099, currency: "USD")
        XCTAssertTrue(assertGolden(s, "USD 10.99"))
        XCTAssertFalse(assertGolden(s, "USD 10.9"))
    }
}

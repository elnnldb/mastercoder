import XCTest
@testable import MasterCoderSwift

final class Lab0702ISPStrategiesTests: XCTestCase {
    func testPricing() {
        XCTAssertEqual(Pricing.quote(FlatFee(50), base: 100), 150)
        XCTAssertEqual(Pricing.quote(PercentFee(bps: 1000), base: 1000), 1100)
    }
}

import XCTest
@testable import MasterCoderSwift

final class Lab0101ProtocolWitnessTests: XCTestCase {
    func testRoundTrip() {
        XCTAssertEqual(roundTrip(QuoteSerializer(), value: "hi"), "hi")
    }
}

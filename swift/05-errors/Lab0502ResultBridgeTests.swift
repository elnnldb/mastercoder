import XCTest
@testable import MasterCoderSwift

final class Lab0502ResultBridgeTests: XCTestCase {
    func testBridge() throws {
        let r = resultOf { try parseU8("7") }
        XCTAssertEqual(try getOrThrow(r), 7)
    }
}

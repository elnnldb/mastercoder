import XCTest
@testable import MasterCoderSwift

final class Lab0602LazyPipelineTests: XCTestCase {
    func testPipeline() {
        XCTAssertEqual(evenSquares(Array(0..<6)), [0, 4, 16])
    }
}

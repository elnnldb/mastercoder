import XCTest
@testable import MasterCoderSwift

final class Lab1102TargetGraphTests: XCTestCase {
    func testGraph() {
        XCTAssertTrue(dependsOn(from: "A", to: "B", edges: [("A", "B")]))
        XCTAssertEqual(topoHint(aBeforeB: true), ["A", "B"])
    }
}

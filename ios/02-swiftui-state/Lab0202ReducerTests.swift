import XCTest
@testable import MasterCoderIOS

final class Lab0202ReducerTests: XCTestCase {
    func testReduceDerived() {
        var s = CounterState(value: 1)
        s = reduce(s, .add(2))
        XCTAssertEqual(s.value, 3)
        XCTAssertFalse(s.isEven)
        s = reduce(s, .set(4))
        XCTAssertTrue(s.isEven)
    }
}

import XCTest
@testable import MasterCoderIOS

final class Lab0201ObservableStoreTests: XCTestCase {
    func testIntents() {
        let s = CounterStore()
        s.send(.inc); s.send(.inc); s.send(.dec)
        XCTAssertEqual(s.count, 1)
        s.send(.reset)
        XCTAssertEqual(s.count, 0)
    }
}

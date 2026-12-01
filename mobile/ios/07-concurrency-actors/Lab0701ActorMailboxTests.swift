import XCTest
@testable import MasterCoderIOS

final class Lab0701ActorMailboxTests: XCTestCase {
    func testConcurrentInc() async {
        let c = CounterActor()
        await withTaskGroup(of: Void.self) { g in
            for _ in 0..<100 { g.addTask { await c.inc() } }
        }
        let v = await c.get()
        XCTAssertEqual(v, 100)
        await c.add(5)
        let afterAdd = await c.get()
        XCTAssertEqual(afterAdd, 105)
        await c.reset()
        let afterReset = await c.get()
        XCTAssertEqual(afterReset, 0)
    }
}

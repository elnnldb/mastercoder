import XCTest
@testable import MasterCoderSwift

final class Lab1402BackpressureTests: XCTestCase {
    func testPullDoesNotRunAhead() async {
        let counter = ProduceCounter()
        let seq = PullSequence([1, 2, 3, 4, 5], produced: counter)
        let got = await takeFirst(seq, limit: 2)
        XCTAssertEqual(got, [1, 2])
        XCTAssertEqual(counter.count, 2)
    }

    func testFullDrainProducesAll() async {
        let counter = ProduceCounter()
        let seq = PullSequence(["a", "b", "c"], produced: counter)
        var all: [String] = []
        for await x in seq { all.append(x) }
        XCTAssertEqual(all, ["a", "b", "c"])
        XCTAssertEqual(counter.count, 3)
    }
}

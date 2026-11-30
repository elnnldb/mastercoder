import XCTest
@testable import MasterCoderSwift

final class Lab1401CancelTreeTests: XCTestCase {
    func testCancelStopsSlowChildren() async {
        // Fast cancel: few (ideally zero) children finish 200ms work.
        let finished = await runCancelTree(count: 5, workMs: 200, cancelAfterMs: 20)
        XCTAssertLessThan(finished.count, 5)
    }

    func testCooperativeSleepThrowsOnCancel() async {
        let task = Task {
            try await cooperativeSleep(ms: 500)
        }
        try? await Task.sleep(nanoseconds: 20_000_000)
        task.cancel()
        do {
            _ = try await task.value
            XCTFail("expected CancellationError")
        } catch is CancellationError {
            // ok
        } catch {
            XCTFail("unexpected \(error)")
        }
    }
}

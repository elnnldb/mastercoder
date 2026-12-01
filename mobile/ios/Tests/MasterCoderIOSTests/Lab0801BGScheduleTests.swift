import XCTest
@testable import MasterCoderIOS

final class Lab0801BGScheduleTests: XCTestCase {
    func testSchedule() {
        var s = BGScheduler()
        s.submit(BGTaskRequest(identifier: "refresh", earliestBeginDate: 100))
        s.submit(BGTaskRequest(identifier: "refresh", earliestBeginDate: 200))
        XCTAssertEqual(s.pending.count, 1)
        XCTAssertEqual(s.pending[0].earliestBeginDate, 200)
        s.cancel("refresh")
        XCTAssertTrue(s.pending.isEmpty)
    }
}

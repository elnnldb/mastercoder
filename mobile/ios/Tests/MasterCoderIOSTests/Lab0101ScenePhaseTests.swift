import XCTest
@testable import MasterCoderIOS

final class Lab0101ScenePhaseTests: XCTestCase {
    func testHappyPath() {
        var p = ScenePhase.active
        p = applyScene(phase: p, event: .willResignActive)!
        p = applyScene(phase: p, event: .didEnterBackground)!
        p = applyScene(phase: p, event: .willEnterForeground)!
        p = applyScene(phase: p, event: .didBecomeActive)!
        XCTAssertEqual(p, .active)
        XCTAssertNil(applyScene(phase: .active, event: .didEnterBackground))
    }
}

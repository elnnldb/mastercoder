import XCTest
@testable import MasterCoderIOS

final class Lab0001SandboxTests: XCTestCase {
    func testClassify() {
        XCTAssertEqual(classifySandboxPath("/var/mobile/Containers/Data/Application/UUID/Documents/a"), .documents)
        XCTAssertEqual(classifySandboxPath("/Library/Caches/img"), .caches)
        XCTAssertEqual(classifySandboxPath("/tmp/x"), .tmp)
        XCTAssertEqual(classifySandboxPath("/App.app/Info.plist"), .bundle)
        XCTAssertEqual(classifySandboxPath("/elsewhere"), .unknown)
    }
}

import XCTest
@testable import MasterCoderIOS

final class Lab0601PrefsTests: XCTestCase {
    func testPrefs() {
        let p = InMemoryPreferences()
        p.set("dark", forKey: "theme")
        XCTAssertEqual(p.string(forKey: "theme"), "dark")
        p.remove("theme")
        XCTAssertNil(p.string(forKey: "theme"))
    }
}

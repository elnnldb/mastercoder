import XCTest
@testable import MasterCoderIOS

final class Lab1001A11yTests: XCTestCase {
    func testLabels() {
        let b = a11yButton("Save", hint: "Persists")
        XCTAssertEqual(b.label, "Save")
        XCTAssertTrue(b.traits.contains("button"))
        XCTAssertEqual(a11yImage(description: "Avatar").traits, ["image"])
    }
}

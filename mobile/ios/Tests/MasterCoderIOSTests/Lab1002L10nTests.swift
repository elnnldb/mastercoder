import XCTest
@testable import MasterCoderIOS

final class Lab1002L10nTests: XCTestCase {
    func testCatalog() {
        let c = L10nCatalog(tables: [
            "en": ["hello": "Hello"],
            "es": ["hello": "Hola"],
        ])
        XCTAssertEqual(c.t("hello", locale: "es"), "Hola")
        XCTAssertEqual(c.t("hello", locale: "de"), "Hello")
        XCTAssertEqual(c.t("missing", locale: "en"), "missing")
    }
}

import XCTest
@testable import MasterCoderIOS

final class Lab1601DSYMTableTests: XCTestCase {
    func testLookup() {
        var t = DSYMSymbolTable()
        t.add(address: 0x1000, symbol: "MyApp.ViewController.viewDidLoad")
        t.add(address: 0x2000, symbol: "MyApp.NetworkClient.fetch")
        XCTAssertEqual(t.symbol(for: 0x1000), "MyApp.ViewController.viewDidLoad")
        XCTAssertEqual(t.symbol(for: 0x2000), "MyApp.NetworkClient.fetch")
        XCTAssertNil(t.symbol(for: 0x9999))
    }

    func testInitEntries() {
        let t = DSYMSymbolTable(entries: [(0x10, "a"), (0x20, "b")])
        XCTAssertEqual(t.symbol(for: 0x10), "a")
        XCTAssertEqual(t.symbol(for: 0x20), "b")
    }
}

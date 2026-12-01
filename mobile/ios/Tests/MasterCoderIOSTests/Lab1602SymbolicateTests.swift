import XCTest
@testable import MasterCoderIOS

final class Lab1602SymbolicateTests: XCTestCase {
    func testSymbolicateWithFallback() {
        let table = DSYMSymbolTable(entries: [
            (0x1000, "MyApp.ViewController.viewDidLoad"),
            (0x2000, "MyApp.NetworkClient.fetch"),
        ])
        let out = Symbolicate.frames(
            [CrashFrame(address: 0x1000), CrashFrame(address: 0x2000), CrashFrame(address: 0x9999)],
            using: table
        )
        XCTAssertEqual(out, [
            "MyApp.ViewController.viewDidLoad",
            "MyApp.NetworkClient.fetch",
            "0x9999",
        ])
    }
}

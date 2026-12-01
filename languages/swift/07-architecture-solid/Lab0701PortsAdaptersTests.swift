import XCTest
@testable import MasterCoderSwift

final class Lab0701PortsAdaptersTests: XCTestCase {
    func testTransfer() throws {
        var ledger = InMemoryLedger()
        ledger.balances = ["a": 100, "b": 0]
        var svc = TransferService(ledger: ledger)
        try svc.transfer(from: "a", to: "b", amount: 40)
        XCTAssertEqual(svc.ledger.balance("a"), 60)
        XCTAssertEqual(svc.ledger.balance("b"), 40)
    }
}

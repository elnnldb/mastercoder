import XCTest
@testable import MasterCoderIOS

final class Lab0602KeychainTests: XCTestCase {
    func testVault() throws {
        let k = FakeKeychain()
        let d = Data("secret".utf8)
        try k.save(account: "token", data: d)
        XCTAssertEqual(try k.load(account: "token"), d)
        XCTAssertThrowsError(try k.save(account: "token", data: d))
        try k.delete(account: "token")
        XCTAssertNil(try k.load(account: "token"))
        XCTAssertThrowsError(try k.delete(account: "token"))
        try k.upsert(account: "token", data: Data("a".utf8))
        try k.upsert(account: "token", data: Data("b".utf8))
        XCTAssertEqual(try k.load(account: "token"), Data("b".utf8))
    }
}

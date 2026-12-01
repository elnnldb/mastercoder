import XCTest
@testable import MasterCoderSwift

final class Lab0801BuilderTests: XCTestCase {
    func testBuilder() throws {
        let q = try QueryBuilder().table("users").select("id", "name").limit(10).build()
        XCTAssertEqual(q.sql(), "SELECT id, name FROM users LIMIT 10")
    }
}

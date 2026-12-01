import XCTest
@testable import MasterCoderIOS

final class Lab0501URLMockTests: XCTestCase {
    func testMockGet() throws {
        let mock = MockTransport()
        mock.stubs["GET /ping"] = HTTPResponse(status: 200, body: "pong")
        let client = APIClient(transport: mock)
        XCTAssertEqual(try client.get("/ping"), "pong")
        XCTAssertThrowsError(try client.get("/missing"))
    }

    func testURLProtocolStubKeyAndSessionFetch() async throws {
        MockURLProtocol.reset()
        MockURLProtocol.stubs["GET /ping"] = HTTPResponse(status: 200, body: "pong")
        let session = MockURLProtocol.makeSession()
        let url = URL(string: "https://api.test/ping")!
        let (data, response) = try await session.data(from: url)
        let http = try XCTUnwrap(response as? HTTPURLResponse)
        XCTAssertEqual(http.statusCode, 200)
        XCTAssertEqual(String(decoding: data, as: UTF8.self), "pong")
        XCTAssertEqual(MockURLProtocol.lastRequest?.url?.path, "/ping")
        XCTAssertEqual(MockURLProtocol.stubKey(for: URLRequest(url: url)), "GET /ping")
        MockURLProtocol.reset()
    }

    func testURLProtocolMissingStubFails() async {
        MockURLProtocol.reset()
        let session = MockURLProtocol.makeSession()
        let url = URL(string: "https://api.test/nope")!
        do {
            _ = try await session.data(from: url)
            XCTFail("expected failure")
        } catch {
            // URLProtocol surfaced TransportError.notStubbed via didFailWithError
        }
        MockURLProtocol.reset()
    }
}

import Foundation
/// Lab 05-01 — URLProtocol mock + injectable transport
/// WHY: Network tests must not hit the wire; URLProtocol is the Foundation seam.
/// WORKED EXAMPLE: stub GET https://api.test/ping → 200 "pong"
/// HARD MODE: Wipe; rebuild blind.
///
/// Production: register MockURLProtocol on an ephemeral URLSessionConfiguration.
/// Tests: use MockTransport synchronously, or exercise MockURLProtocol stubs.

public struct HTTPRequest: Equatable {
    public var method: String
    public var path: String
    public init(method: String = "GET", path: String) {
        self.method = method
        self.path = path
    }
}

public struct HTTPResponse: Equatable {
    public var status: Int
    public var body: String
    public init(status: Int, body: String) {
        self.status = status
        self.body = body
    }
}

public protocol HTTPTransport {
    func perform(_ request: HTTPRequest) throws -> HTTPResponse
}

public enum TransportError: Error, Equatable {
    case notStubbed(String)
    case badStatus(Int)
}

/// Sync fake used by ViewModels / APIClient without spinning URLSession.
public final class MockTransport: HTTPTransport {
    public var stubs: [String: HTTPResponse] = [:]
    public init() {}
    public func perform(_ request: HTTPRequest) throws -> HTTPResponse {
        let key = "\(request.method) \(request.path)"
        guard let r = stubs[key] else { throw TransportError.notStubbed(key) }
        return r
    }
}

/// Foundation URLProtocol stub — same mental model as production URLSession tests.
public final class MockURLProtocol: URLProtocol {
    /// Keyed by "METHOD path" e.g. "GET /ping"
    public static var stubs: [String: HTTPResponse] = [:]
    public static var lastRequest: URLRequest?

    public static func reset() {
        stubs = [:]
        lastRequest = nil
    }

    public static func stubKey(for request: URLRequest) -> String {
        let method = request.httpMethod ?? "GET"
        let path = request.url?.path ?? "/"
        return "\(method) \(path)"
    }

    public override class func canInit(with request: URLRequest) -> Bool { true }

    public override class func canonicalRequest(for request: URLRequest) -> URLRequest { request }

    public override func startLoading() {
        Self.lastRequest = request
        let key = Self.stubKey(for: request)
        guard let stub = Self.stubs[key] else {
            client?.urlProtocol(self, didFailWithError: TransportError.notStubbed(key))
            return
        }
        let url = request.url ?? URL(string: "https://mock.invalid")!
        let response = HTTPURLResponse(
            url: url,
            statusCode: stub.status,
            httpVersion: "HTTP/1.1",
            headerFields: ["Content-Type": "text/plain"]
        )!
        let data = Data(stub.body.utf8)
        client?.urlProtocol(self, didReceive: response, cacheStoragePolicy: .notAllowed)
        client?.urlProtocol(self, didLoad: data)
        client?.urlProtocolDidFinishLoading(self)
    }

    public override func stopLoading() {}

    /// Ephemeral session that only talks to MockURLProtocol (no network).
    public static func makeSession() -> URLSession {
        let config = URLSessionConfiguration.ephemeral
        config.protocolClasses = [MockURLProtocol.self]
        return URLSession(configuration: config)
    }
}

public struct APIClient {
    public var transport: HTTPTransport
    public init(transport: HTTPTransport) { self.transport = transport }
    public func get(_ path: String) throws -> String {
        let r = try transport.perform(HTTPRequest(path: path))
        guard (200..<300).contains(r.status) else { throw TransportError.badStatus(r.status) }
        return r.body
    }
}

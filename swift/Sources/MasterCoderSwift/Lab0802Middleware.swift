/// Lab 08-02 — Middleware
public typealias Handler = (inout [String: String]) -> [String: String]
public typealias Middleware = (@escaping Handler) -> Handler

public func applyMiddleware(_ handler: @escaping Handler, _ mws: Middleware...) -> Handler {
    mws.reversed().reduce(handler) { acc, mw in mw(acc) }
}

public func addRequestID(_ next: @escaping Handler) -> Handler {
    { req in
        if req["request_id"] == nil { req["request_id"] = "req-1" }
        return next(&req)
    }
}

public func echoHandler(_ req: inout [String: String]) -> [String: String] {
    ["ok": "true", "echo": req["body"] ?? "", "request_id": req["request_id"] ?? ""]
}

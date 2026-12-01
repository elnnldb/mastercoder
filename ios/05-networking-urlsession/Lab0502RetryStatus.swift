/// Lab 05-02 — Retry / status mapping
/// WHY: Blind retries amplify outages; map 429/5xx carefully.
/// WORKED EXAMPLE: shouldRetry(503)=true; mapStatus(404)=.notFound
/// HARD MODE: Wipe; rebuild blind.
public enum APIStatus: Equatable {
    case ok, notFound, unauthorized, server, rateLimited, other(Int)
}

public func mapStatus(_ code: Int) -> APIStatus {
    switch code {
    case 200..<300: return .ok
    case 401, 403: return .unauthorized
    case 404: return .notFound
    case 429: return .rateLimited
    case 500..<600: return .server
    default: return .other(code)
    }
}

public func shouldRetry(_ code: Int, attempt: Int, maxAttempts: Int = 3) -> Bool {
    guard attempt < maxAttempts else { return false }
    switch mapStatus(code) {
    case .server, .rateLimited: return true
    default: return false
    }
}

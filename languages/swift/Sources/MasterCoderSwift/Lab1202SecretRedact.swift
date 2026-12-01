/// Lab 12-02 — Secret redaction
private let secretKeys: Set<String> = ["password", "token", "secret", "authorization", "api_key"]

public func redact(_ data: [String: Any]) -> [String: Any] {
    var out: [String: Any] = [:]
    for (k, v) in data {
        if secretKeys.contains(k.lowercased()) {
            out[k] = "***"
        } else if let nested = v as? [String: Any] {
            out[k] = redact(nested)
        } else {
            out[k] = v
        }
    }
    return out
}

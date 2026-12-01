/// Lab 12-01 — Bounded parse
public enum PayloadError: Error { case tooLarge, invalid }

public func parseKV(_ raw: String, maxBytes: Int = 256, maxPairs: Int = 16) throws -> [String: String] {
    guard raw.utf8.count <= maxBytes else { throw PayloadError.tooLarge }
    if raw.isEmpty { return [:] }
    let parts = raw.split(separator: "&")
    guard parts.count <= maxPairs else { throw PayloadError.tooLarge }
    var out: [String: String] = [:]
    for part in parts {
        let kv = part.split(separator: "=", maxSplits: 1)
        guard kv.count == 2, !kv[0].isEmpty else { throw PayloadError.invalid }
        out[String(kv[0])] = String(kv[1])
    }
    return out
}

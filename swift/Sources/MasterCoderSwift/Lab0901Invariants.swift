/// Lab 09-01 — Idempotent normalize
public func normalizePath(_ path: String) -> String {
    var parts: [String] = []
    for part in path.split(separator: "/") {
        let p = String(part)
        if p == "" || p == "." { continue }
        if p == ".." { if !parts.isEmpty { parts.removeLast() }; continue }
        parts.append(p)
    }
    return "/" + parts.joined(separator: "/")
}

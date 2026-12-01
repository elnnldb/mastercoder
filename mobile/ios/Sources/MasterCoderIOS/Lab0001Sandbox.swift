/// Lab 00-01 — Sandbox path classifier
/// WHY: Writing outside the container is a review reject / runtime kill.
/// WORKED EXAMPLE: classify("/var/mobile/.../Documents/a")=.documents
/// HARD MODE: Wipe; rebuild blind.
public enum SandboxArea: String, Equatable {
    case documents, caches, tmp, bundle, unknown
}

public func classifySandboxPath(_ path: String) -> SandboxArea {
    let p = path.lowercased()
    if p.contains("/documents") { return .documents }
    if p.contains("/library/caches") || p.contains("/caches") { return .caches }
    if p.contains("/tmp") || p.hasSuffix("/tmp") { return .tmp }
    if p.contains(".app/") || p.hasSuffix(".app") { return .bundle }
    return .unknown
}

/// Lab 11-01 — Semver
public struct Version: Equatable, CustomStringConvertible {
    public let major: Int, minor: Int, patch: Int
    public var description: String { "\(major).\(minor).\(patch)" }
    public func bumpMinor() -> Version { Version(major: major, minor: minor + 1, patch: 0) }
}

public func parseVersion(_ text: String) -> Version? {
    let parts = text.split(separator: ".").compactMap { Int($0) }
    guard parts.count == 3 else { return nil }
    return Version(major: parts[0], minor: parts[1], patch: parts[2])
}

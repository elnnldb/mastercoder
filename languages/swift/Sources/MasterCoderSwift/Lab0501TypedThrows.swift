/// Lab 05-01 — Typed errors
public enum ParseError: Error, Equatable { case invalid, overflow }

public func parseU8(_ text: String) throws -> UInt8 {
    guard let n = Int(text) else { throw ParseError.invalid }
    guard n >= 0 && n <= 255 else { throw ParseError.overflow }
    return UInt8(n)
}

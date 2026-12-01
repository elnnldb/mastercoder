/// Lab 16-02 — Symbolicate a crash frame list via dSYM table
/// WHY: Triage needs human symbols for each frame address.
/// WORKED EXAMPLE: [0x1000, 0x2000, 0x9999] → known, known, hex fallback
/// HARD MODE: Wipe; rebuild blind.
/// FIDELITY: Host façade — not Apple atos / real dSYM DWARF.
public struct CrashFrame {
    public let address: UInt64
    public init(address: UInt64) { self.address = address }
}

public enum Symbolicate {
    /// Map each frame; unknown addresses become `0x…` hex fallback.
    public static func frames(_ frames: [CrashFrame], using table: DSYMSymbolTable) -> [String] {
        frames.map { f in
            if let s = table.symbol(for: f.address) {
                return s
            }
            return String(format: "0x%llx", f.address)
        }
    }
}

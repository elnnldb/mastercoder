/// Lab 16-01 — Synthetic dSYM-like address→symbol table
/// WHY: Crash addresses are useless without a mapping table (dSYM façade).
/// WORKED EXAMPLE: 0x1000 → MyApp.ViewController.viewDidLoad
/// HARD MODE: Wipe; rebuild blind.
/// FIDELITY: Host façade — not Apple atos / real dSYM DWARF.
public struct DSYMSymbolTable {
    private var map: [UInt64: String]

    public init(entries: [(UInt64, String)] = []) {
        var m: [UInt64: String] = [:]
        for (addr, name) in entries {
            m[addr] = name
        }
        self.map = m
    }

    public mutating func add(address: UInt64, symbol: String) {
        map[address] = symbol
    }

    public func symbol(for address: UInt64) -> String? {
        map[address]
    }
}

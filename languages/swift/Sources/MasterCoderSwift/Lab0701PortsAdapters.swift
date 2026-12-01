/// Lab 07-01 — Ports & adapters
public protocol LedgerPort {
    func balance(_ account: String) -> Int
    mutating func apply(_ account: String, delta: Int) throws
}

public struct InMemoryLedger: LedgerPort {
    public var balances: [String: Int] = [:]
    public init() {}
    public func balance(_ account: String) -> Int { balances[account, default: 0] }
    public mutating func apply(_ account: String, delta: Int) throws {
        let next = balance(account) + delta
        guard next >= 0 else { throw MathError.divideByZero }
        balances[account] = next
    }
}

public struct TransferService {
    public var ledger: InMemoryLedger
    public init(ledger: InMemoryLedger) { self.ledger = ledger }
    public mutating func transfer(from: String, to: String, amount: Int) throws {
        guard amount > 0 else { throw MathError.divideByZero }
        try ledger.apply(from, delta: -amount)
        try ledger.apply(to, delta: amount)
    }
}

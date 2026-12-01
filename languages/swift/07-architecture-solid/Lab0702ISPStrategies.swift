/// Lab 07-02 — ISP strategies
public protocol PricingStrategy {
    func price(baseCents: Int) -> Int
}

public struct FlatFee: PricingStrategy {
    public let fee: Int
    public init(_ fee: Int) { self.fee = fee }
    public func price(baseCents: Int) -> Int { baseCents + fee }
}

public struct PercentFee: PricingStrategy {
    public let bps: Int
    public init(bps: Int) { self.bps = bps }
    public func price(baseCents: Int) -> Int { baseCents + (baseCents * bps) / 10_000 }
}

public enum Pricing {
    public static func quote(_ s: any PricingStrategy, base: Int) -> Int {
        s.price(baseCents: base)
    }
}

/// Lab 11-02 — OCP strategy
///
/// **WHY:** Open/Closed: extend pricing by adding strategies, not by editing
/// `Cart` with `if (type == bulk)`. Production carts accumulate pricing rules;
/// strategy objects keep the cart closed for modification.
///
/// **WORKED EXAMPLE:** `Cart(FlatRate(100)).total(3)` → `300`;
/// `Cart(BulkDiscount()).total(5)` → `500`; `.total(10)` → `900` (10% off).
///
/// **HARD MODE:** After green, delete bodies, re-implement blind in 48h.

// COMPLETE WORKING IMPLEMENTATION — NO UnimplementedError, NO TODO

abstract class PricingStrategy {
  int priceCents(int units);
}

class FlatRate implements PricingStrategy {
  final int perUnit;
  FlatRate(this.perUnit);
  @override
  int priceCents(int units) => units * perUnit;
}

class BulkDiscount implements PricingStrategy {
  @override
  int priceCents(int units) {
    const perUnit = 100;
    final raw = units * perUnit;
    // Threshold: >= 10 units → 10% off (900 for 10), else flat 100/unit.
    return units >= 10 ? (raw * 0.9).round() : raw;
  }
}

class Cart {
  PricingStrategy strategy;
  Cart(this.strategy);
  int total(int units) => strategy.priceCents(units);
}

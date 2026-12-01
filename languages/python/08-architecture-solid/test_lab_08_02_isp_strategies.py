from lab_08_02_isp_strategies import FlatFee, PercentFee, PricingRegistry

def test_pricing():
    PricingRegistry.register("flat", FlatFee(50))
    PricingRegistry.register("pct", PercentFee(1000))  # 10%
    assert PricingRegistry.price("flat", 100) == 150
    assert PricingRegistry.price("pct", 1000) == 1100

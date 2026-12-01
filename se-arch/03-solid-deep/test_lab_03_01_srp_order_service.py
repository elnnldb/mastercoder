from lab_03_01_srp_order_service import OrderLine, OrderPricing, OrderRepository, OrderService


def test_place_order():
    svc = OrderService(OrderPricing(), OrderRepository())
    total = svc.place("o1", [OrderLine("sku", 2, 500)])
    assert total == 1000
    assert svc.repo.get("o1") is not None

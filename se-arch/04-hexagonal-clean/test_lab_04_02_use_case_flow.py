from lab_04_02_use_case_flow import InventoryPort, OrderStore, EventLog, PlaceOrder


def test_happy_path():
    inv = InventoryPort(stock={"sku": 5})
    store, events = OrderStore(), EventLog()
    ok = PlaceOrder(inv, store, events).run("o1", "sku", 2)
    assert ok and store.rows["o1"]["qty"] == 2
    assert events.events == ["OrderPlaced"]
    assert inv.stock["sku"] == 3


def test_stockout():
    inv = InventoryPort(stock={"sku": 1})
    assert not PlaceOrder(inv, OrderStore(), EventLog()).run("o1", "sku", 2)

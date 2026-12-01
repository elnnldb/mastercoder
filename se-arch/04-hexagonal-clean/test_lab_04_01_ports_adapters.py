from lab_04_01_ports_adapters import InMemoryOrderAdapter, CreateOrderUseCase
import pytest


def test_create():
    uc = CreateOrderUseCase(InMemoryOrderAdapter())
    oid = uc.execute("sku", 3)
    assert oid.startswith("ord-")


def test_bad_qty():
    uc = CreateOrderUseCase(InMemoryOrderAdapter())
    with pytest.raises(ValueError):
        uc.execute("sku", 0)

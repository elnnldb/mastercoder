import pytest
from lab_06_01_typed_descriptor import Product

def test_product():
    p = Product(2, 50)
    assert p.total_cents() == 100
    with pytest.raises(ValueError):
        p.qty = -1

import pytest
from lab_08_01_ports_adapters import InMemoryLedger, TransferService

def test_transfer():
    ledger = InMemoryLedger({"a": 100, "b": 0})
    TransferService(ledger).transfer("a", "b", 40)
    assert ledger.get_balance("a") == 60
    assert ledger.get_balance("b") == 40
    with pytest.raises(ValueError):
        TransferService(ledger).transfer("a", "b", 1000)

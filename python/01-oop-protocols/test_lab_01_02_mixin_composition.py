from datetime import datetime, timedelta, timezone
from lab_01_02_mixin_composition import AuditedAccount
import pytest

def test_audited_deposit():
    a = AuditedAccount("ada", 0)
    assert a.deposit(10) == 10
    with pytest.raises(ValueError):
        a.deposit(-1)
    assert a.age_seconds(a.created_at + timedelta(seconds=5)) == pytest.approx(5)

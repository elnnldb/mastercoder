from lab_08_01_contract_schema import validate, contract_ok


SCHEMA = {"id": str, "qty": int}


def test_ok():
    assert contract_ok({"id": "a", "qty": 1}, SCHEMA)


def test_errors():
    errs = validate({"id": 1}, SCHEMA)
    assert "type:id" in errs and "missing:qty" in errs

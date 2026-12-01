from lab_15_02_containment_order import is_valid_order, next_step, CANONICAL

def test_order():
    assert is_valid_order(list(CANONICAL))
    assert not is_valid_order(["recover", "isolate"])
    assert next_step(set()) == "isolate"
    assert next_step(set(CANONICAL)) is None

from lab_02_03_exactly_once_sketch import IdempotentProcessor


def test_effect_once():
    p: IdempotentProcessor[str, int] = IdempotentProcessor()
    out = []
    assert p.process("k1", 10, out.append) is True
    assert p.process("k1", 10, out.append) is False
    assert out == [10]
    assert p.effects == 1

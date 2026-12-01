from lab_16_02_tamper_evident_chain import HashChain


def test_chain():
    c = HashChain()
    c.append("a")
    c.append("b")
    assert c.verify()
    c.entries[0] = ("TAMPER", c.entries[0][1])
    assert not c.verify()

from lab_08_01_address_space import AddressSpace, UaNode


def test_address_space():
    sp = AddressSpace()
    sp.add(UaNode("ns=1;i=1", "Plant", "Object"))
    sp.add(UaNode("ns=1;i=2", "Temp", "Variable", value=20.0), parent_id="ns=1;i=1")
    assert sp.nodes["ns=1;i=1"].children == ["ns=1;i=2"]
    assert sp.nodes["ns=1;i=2"].value == 20.0

import pytest
from lab_08_01_address_space import AddressSpace, UaNode
from lab_08_02_node_browse_read import browse, read_value


def test_browse_read():
    sp = AddressSpace()
    sp.add(UaNode("1", "Root", "Object"))
    sp.add(UaNode("2", "Rpm", "Variable", value=1200), parent_id="1")
    assert browse(sp, "1") == ["2"]
    assert read_value(sp, "2") == 1200
    with pytest.raises(ValueError):
        read_value(sp, "1")

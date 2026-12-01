from lab_05_01_ab_slot_ota import AbOta


def test_ab():
    o = AbOta()
    assert o.write_inactive("1.1.0") == "B"
    o.switch()
    assert o.running == "1.1.0"
    o.rollback()
    assert o.running == "1.0.0"

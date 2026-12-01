from lab_10_01_zone_model import level_of


def test_levels():
    assert level_of("plc") == 1
    assert level_of("cloud") == 5

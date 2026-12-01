from lab_08_02_zone_matrix import allowed

def test_paths():
    assert allowed("internet", "web")
    assert allowed("web", "app")
    assert not allowed("internet", "data")
    assert not allowed("web", "data")

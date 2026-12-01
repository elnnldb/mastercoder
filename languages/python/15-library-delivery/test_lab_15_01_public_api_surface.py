from lab_15_01_public_api_surface import public_names, ensure_api

def test_api_surface():
    names = ["foo", "_bar", "baz"]
    assert public_names(names) == ["baz", "foo"]
    assert ensure_api(names, {"foo", "baz"}) == []
    assert ensure_api(names, {"foo"}) == ["baz"]

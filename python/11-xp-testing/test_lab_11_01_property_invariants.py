from lab_11_01_property_invariants import normalize_path, encode_pairs, decode_pairs

def test_idempotent_and_roundtrip():
    p = normalize_path("/a/./b/../c")
    assert p == "/a/c"
    assert normalize_path(p) == p
    pairs = [("a", "1"), ("b", "2")]
    assert decode_pairs(encode_pairs(pairs)) == pairs

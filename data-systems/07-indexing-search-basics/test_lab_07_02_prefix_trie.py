from lab_07_02_prefix_trie import Trie


def test_trie():
    t = Trie()
    for w in ("cat", "car", "dog"):
        t.insert(w)
    assert t.autocomplete("ca") == ["car", "cat"]
    assert t.autocomplete("z") == []

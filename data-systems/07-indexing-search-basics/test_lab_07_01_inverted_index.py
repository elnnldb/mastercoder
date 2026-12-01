from lab_07_01_inverted_index import InvertedIndex


def test_inverted():
    idx = InvertedIndex()
    idx.add("1", "cat sat")
    idx.add("2", "cat dog")
    assert idx.search("cat") == {"1", "2"}
    assert idx.search_and("cat", "dog") == {"2"}

from lab_10_01_microbatch_window import microbatch


def test_microbatch():
    assert microbatch([1, 2, 3], 2) == [[1, 2], [3]]

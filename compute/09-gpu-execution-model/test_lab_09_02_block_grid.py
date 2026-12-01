from lab_09_02_block_grid import blocks_needed, global_id, in_range


def test_grid():
    assert blocks_needed(1000, 256) == 4
    assert global_id(1, 5, 256) == 261
    assert in_range(999, 1000)
    assert not in_range(1000, 1000)

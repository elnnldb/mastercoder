from lab_05_02_process_pool_map import parallel_square

def test_parallel_square():
    assert parallel_square([1, 2, 3], workers=2) == [1, 4, 9]
    assert parallel_square([]) == []

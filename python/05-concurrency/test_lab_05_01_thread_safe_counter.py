from lab_05_01_thread_safe_counter import hammer

def test_hammer():
    assert hammer(8, 500) == 4000

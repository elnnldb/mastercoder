from lab_09_02_interlock_chain import permit


def test_interlock():
    assert permit(True, [True, True, True])
    assert not permit(True, [True, False, True])
    assert not permit(False, [True, True, True])

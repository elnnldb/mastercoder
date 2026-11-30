from lab_10_02_compose_pipeline import compose, pipe, clamp

def test_compose_pipe():
    f = compose(lambda x: x + 1, lambda x: x * 2)
    assert f(3) == 7
    assert pipe(10, clamp(0, 5), lambda x: x * 2) == 10

from lab_09_01_gate_pipeline import run_pipeline, pipeline_passed


def test_short_circuit():
    calls = []

    def lint():
        calls.append("lint")
        return True

    def test():
        calls.append("test")
        return False

    def sec():
        calls.append("sec")
        return True

    res = run_pipeline([("lint", lint), ("test", test), ("sec", sec)])
    assert [r.name for r in res] == ["lint", "test"]
    assert not pipeline_passed(res)
    assert calls == ["lint", "test"]

from lab_06_02_reuse_detector import ReuseDetector


def test_detector():
    d = ReuseDetector(4)
    assert d.check_blob(b"abcdCT") == b"abcd"
    try:
        d.check_blob(b"abcdXX")
        assert False
    except ValueError as e:
        assert "reuse" in str(e)

from lab_09_02_transcript import Transcript


def test_order_matters():
    a = Transcript()
    a.add("ch", b"1")
    a.add("sh", b"2")
    b = Transcript()
    b.add("sh", b"2")
    b.add("ch", b"1")
    assert a.digest() != b.digest()

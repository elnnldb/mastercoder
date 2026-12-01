from lab_11_02_quorum_write import QuorumCluster


def test_quorum():
    c = QuorumCluster(3, 2)
    assert c.write("k", "v")
    c.kill(0)
    assert c.write("k", "v2")
    c.kill(1)
    assert not c.write("k", "v3")

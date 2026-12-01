from lab_11_01_leader_follower import Replica, LeaderFollower


def test_replicate():
    lf = LeaderFollower(Replica("L"), [Replica("F1")])
    lf.write("k", "v")
    assert lf.read("k", from_leader=False) is None
    lf.replicate()
    assert lf.read("k", from_leader=False) == "v"

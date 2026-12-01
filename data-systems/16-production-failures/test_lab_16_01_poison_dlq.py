from lab_16_01_poison_dlq import DlqWorker


def test_dlq():
    w: DlqWorker[str] = DlqWorker(3)

    def bad(_: str) -> None:
        raise ValueError("poison")

    for _ in range(3):
        w.handle(1, "x", bad)
    assert w.dlq == ["x"]
    w.handle(2, "y", lambda m: None)
    assert w.ok == ["y"]

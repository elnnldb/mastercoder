from lab_18_02_feature_flags import EvalContext, FlagDef, FlagRegistry, _bucket


def test_disabled_and_missing():
    reg = FlagRegistry({"x": FlagDef("x", enabled=False, percentage=100)})
    assert reg.evaluate("x", EvalContext("u1")) is False
    assert reg.evaluate("missing", EvalContext("u1")) is False


def test_allowlist_beats_percentage():
    reg = FlagRegistry(
        {
            "beta": FlagDef(
                "beta",
                enabled=True,
                allowlist=frozenset({"alice"}),
                percentage=0,
            )
        }
    )
    assert reg.evaluate("beta", EvalContext("alice")) is True
    assert reg.evaluate("beta", EvalContext("bob")) is False


def test_percentage_sticky():
    reg = FlagRegistry({"roll": FlagDef("roll", enabled=True, percentage=50)})
    results = {uid: reg.evaluate("roll", EvalContext(uid)) for uid in ("a", "b", "c", "d", "e")}
    # Sticky: same user always same answer
    for uid, on in results.items():
        assert reg.evaluate("roll", EvalContext(uid)) is on
    # Bucket helper is deterministic
    assert _bucket("roll:a") == _bucket("roll:a")
    assert 0 <= _bucket("roll:a") < 100

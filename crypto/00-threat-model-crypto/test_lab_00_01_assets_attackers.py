from lab_00_01_assets_attackers import AssetKind, Attacker, default_assets, relevant_attackers


def test_default_assets_cover_kinds():
    kinds = {a.kind for a in default_assets()}
    assert AssetKind.PASSWORD_VERIFIER in kinds
    assert AssetKind.DATA_KEY in kinds


def test_public_config_still_needs_integrity():
    pub = next(a for a in default_assets() if a.kind == AssetKind.PUBLIC_CONFIG)
    assert pub.integrity and pub.authenticity
    assert Attacker.ACTIVE_MITM in relevant_attackers(pub)


def test_password_verifier_threats():
    pw = next(a for a in default_assets() if a.kind == AssetKind.PASSWORD_VERIFIER)
    atk = relevant_attackers(pw)
    assert Attacker.OFFLINE_DB_THIEF in atk

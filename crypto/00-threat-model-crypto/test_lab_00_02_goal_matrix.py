from lab_00_02_goal_matrix import Goal, PrimitiveFamily, primitives_for, recommend


def test_hash_alone_not_authenticity():
    assert PrimitiveFamily.HASH not in primitives_for(Goal.AUTHENTICITY)


def test_aead_covers_confidentiality():
    assert PrimitiveFamily.AEAD in primitives_for(Goal.CONFIDENTIALITY)


def test_recommend_kdf_for_stretching():
    assert recommend(Goal.KEY_STRETCHING) == PrimitiveFamily.KDF

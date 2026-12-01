"""Lab 07-02 — toy hash-then-sign / verify

*** NOT FOR PRODUCTION ***
Educational RSA on a SHA-256 digest reduced modulo n. Insecure padding.

WHY: Mental model of sign = private exponentiation; verify = public.

HARD MODE: blank and rebuild in 48h.
"""
from __future__ import annotations

import hashlib

from lab_07_01_toy_rsa_keys import ToyRSAKeyPair


def _digest_int(msg: bytes, n: int) -> int:
    h = hashlib.sha256(msg).digest()
    return int.from_bytes(h, "big") % n


def toy_sign(kp: ToyRSAKeyPair, msg: bytes) -> int:
    m = _digest_int(msg, kp.n)
    return pow(m, kp.d, kp.n)


def toy_verify(kp: ToyRSAKeyPair, msg: bytes, sig: int) -> bool:
    m = _digest_int(msg, kp.n)
    return pow(sig, kp.e, kp.n) == m

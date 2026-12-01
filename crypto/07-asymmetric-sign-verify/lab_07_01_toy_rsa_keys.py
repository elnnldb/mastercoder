"""Lab 07-01 — toy RSA keygen (tiny primes)

*** NOT FOR PRODUCTION ***
Uses tiny primes so tests are instant. Real RSA needs 2048+ bit moduli and
constant-time big-int libraries (use `cryptography` / OpenSSL).

WHY: See that n=pq, e, d with ed≡1 (mod φ(n)).

HARD MODE: blank and rebuild in 48h.
"""
from __future__ import annotations

from dataclasses import dataclass


def egcd(a: int, b: int) -> tuple[int, int, int]:
    if b == 0:
        return a, 1, 0
    g, x, y = egcd(b, a % b)
    return g, y, x - (a // b) * y


def modinv(a: int, m: int) -> int:
    g, x, _ = egcd(a % m, m)
    if g != 1:
        raise ValueError("no inverse")
    return x % m


@dataclass(frozen=True)
class ToyRSAKeyPair:
    n: int
    e: int
    d: int
    # NOT FOR PROD


def toy_rsa_keygen(p: int = 61, q: int = 53, e: int = 17) -> ToyRSAKeyPair:
    """Teaching keygen with fixed tiny primes — NOT FOR PROD."""
    n = p * q
    phi = (p - 1) * (q - 1)
    d = modinv(e, phi)
    return ToyRSAKeyPair(n=n, e=e, d=d)

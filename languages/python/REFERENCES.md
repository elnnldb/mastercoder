# Python — Standards & References

| Module | Spec / Standard | Notes |
|--------|-----------------|-------|
| 00 Data model | [Python Language Reference](https://docs.python.org/3/reference/); [Data model](https://docs.python.org/3/reference/datamodel.html) | Objects, special methods |
| Track-wide style | [PEP 8](https://peps.python.org/pep-0008/) Style Guide | Authoritative style |
| 02 Typing | [PEP 484](https://peps.python.org/pep-0484/) Type Hints; [PEP 526](https://peps.python.org/pep-0526/); [PEP 563](https://peps.python.org/pep-0563/) / [PEP 649](https://peps.python.org/pep-0649/); [typing docs](https://docs.python.org/3/library/typing.html) | Gradual typing |
| 03 Iterators / generators | Language Reference; [PEP 255](https://peps.python.org/pep-0255/); [PEP 342](https://peps.python.org/pep-0342/) | Iterator protocol |
| 04 Async | [PEP 492](https://peps.python.org/pep-0492/) async/await; [PEP 3156](https://peps.python.org/pep-3156/) asyncio; [asyncio docs](https://docs.python.org/3/library/asyncio.html) | Event loop / Task semantics |
| Assignment expressions | [PEP 572](https://peps.python.org/pep-0572/) | Walrus operator |
| 05 Concurrency | `threading` / `multiprocessing` docs; GIL is CPython implementation detail | Not all PEPs |
| 06 Descriptors / metaclasses | Data model § descriptors | |
| 07 Errors / logging | [PEP 282](https://peps.python.org/pep-0282/) logging; Language Reference exceptions | |
| 13 Packaging | [PyPA packaging user guide](https://packaging.python.org/); [PEP 517](https://peps.python.org/pep-0517/); [PEP 518](https://peps.python.org/pep-0518/); [PEP 621](https://peps.python.org/pep-0621/); [PEP 440](https://peps.python.org/pep-0440/) | Build backends, metadata, versions |
| 14 Security | [OWASP](https://owasp.org/); bandit-style rules; never trust `pickle` | |
| 15 Delivery | PyPA; [PyPI](https://pypi.org/); SemVer / PEP 440 | |
| 17 Hypothesis | Property-based testing practice; not a language PEP | |
| Process | [PEP 1](https://peps.python.org/pep-0001/) PEP Purpose and Guidelines | |

**PRIMARY:** [Python Language Reference](https://docs.python.org/3/reference/) + PEPs (8, 484, 492, 572, packaging set).

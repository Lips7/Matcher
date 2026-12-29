"""Exhaustively validate every key-byte mask and overlapping position partition."""
from itertools import product

cases = 0
for folded, key, byte in product((False, True), range(256), range(256)):
    mask = 223 if folded and bytes([key]).isalpha() else 255
    actual = key & mask == byte & mask
    expected = bytes([byte]).lower() == bytes([key]).lower() if folded else key == byte
    if actual != expected:
        raise ValueError((folded, key, byte))
    cases += 1
spans = 0
for n in range(4,65):
    parts = set(range(4))
    if n > 4:
        parts.update(range(n-4,n))
    if n > 8:
        parts.update(range(4,n-4))
    if parts != set(range(n)):
        raise ValueError(n)
    spans += 1
print(cases, 'byte mask comparisons and', spans, 'width partitions verified.')

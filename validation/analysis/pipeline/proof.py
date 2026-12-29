"""Exact scalar oracle for case certificates and the packed endpoint overlap proof."""
import itertools
valid=0
for b in range(256):
    m=0xdf if 65<=b<=90 or 97<=b<=122 else 0xff
    k=b&m
    for x in range(256):
        hit=(x&m)==k
        assert hit==(bytes([x]).lower()==bytes([b]).lower())
        if hit:
            assert (x!=(k|(~m&255)))==(65<=x<=90)
            valid+=1
print('all-byte-pairs',256*256,'folded-pairs',valid)
covered=0
for width in range(4,9):
    for uppercase in itertools.product((0,1),repeat=width):
        assert (any(uppercase[:4]) or any(uppercase[-4:]))==any(uppercase)
        covered+=1
print('packed layouts 4..8',covered)
hidden=b'abcdXwxyz'
assert not hidden[:4].isupper() and not any(65<=b<=90 for b in hidden[:4]+hidden[-4:]) and hidden.lower()!=hidden
print('uncovered-middle counterexample at width',len(hidden))

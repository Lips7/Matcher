"""Post-hoc optimistic model of an edit-local negative certificate. No production changes."""

class Contact:
    """Words are compiled normalized spellings. The table is str.maketrans(mapping).

    add() accepts an input with at least one unhandled normalization change.
    The default assumes source matching already folds ASCII case.
    The result is a tuple of possible-contact flags (radii 0, 1, 2 and exact).
    The counters store only totals. True flags never imply a confirmed hit.
    """
    def __init__(self, keys, table, *, ascii_folded=True):
        self.table=table
        self.ascii_folded=ascii_folded
        self.keys=set(keys)
        assert self.keys and all(self.keys)
        self.features=[]
        for radius in range(3):
            # Missing neighbors outside a word are wildcards, including at text edges.
            self.features.append({(word[max(0,i-radius):i+1],word[i+1:i+1+radius])
                 for word in self.keys for i in range(len(word))})
        self.counts={f'features{r}':len(f) for r,f in enumerate(self.features)}
        for kind in ('0','1','2','exact'):
            self.counts['clear'+kind]=0
            self.counts['clear_B'+kind]=0
        self.counts['contacts_checked']=0

    def add(self,text):
        projected=text.translate(self.table)
        edits=set()
        pos=0
        for c in text:
            value=c.translate(self.table)
            assert value
            if c!=value and not (self.ascii_folded and c.isascii() and value==c.lower()):
                edits.update(range(pos,pos+len(value)))
            pos+=len(value)
        assert edits and pos==len(projected)
        covered=[]
        for radius,table in enumerate(self.features):
            covered.append(any((projected[i-l:i+1],projected[i+1:i+1+r]) in table
                for i in edits for l in range(min(radius,i)+1)
                for r in range(min(radius,len(projected)-1-i)+1)))
        def touches(word):
            start=projected.find(word)
            while start>=0:
                if any(start<=e<start+len(word) for e in edits):return True
                start=projected.find(word,start+1)
            return False
        covered.append(any(touches(w) for w in self.keys))
        assert covered==sorted(covered,reverse=True)
        self.counts['contacts_checked']+=1
        for k,contact in zip(('0','1','2','exact'),covered):
            if contact:continue
            self.counts['clear'+k]+=1
            self.counts['clear_B'+k]+=len(text.encode())
        return tuple(covered)

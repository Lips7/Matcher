"""Adversarial lane distributions and an arithmetic bound against new replays."""
from compare import Counter,depths,slot,layout
def bounded(n,L,full,t):
    if 64<=n<=341*L:return t
    return full

def example(L,n,left):
    keys=[b'a',b'b',b'c',b'd',b'Z'*64]
    d=depths(keys,14,1)
    full=63; q=(n-2)//L
    data=b'.'*left+b'a'*342+b'.'*(n-left-342)
    assert all(not d[slot(data[i*q-1:i*q+3],14)] for i in range(1,L))
    print('lanes',L,'length',n,'run',left,left+342)
    for name,overlap in [('full',full),('adjusted',2),('limited',bounded(n,L,full,2))]:
        stride,width=layout(n,L,overlap)
        filled=Counter();columns=set()
        for lane in range(L):
            for step in range(0 if lane==0 else width-stride,width):
                if data[lane*stride+step]==97:
                    filled[lane]+=1
                    if lane:columns.add(step)
        assert sum(filled.values())==342
        overflow=len(columns)>341 if L==4 else max(filled.values())>341
        assert overflow==(name=='adjusted')
        print(name,'stride',stride,'width',width,'hits',dict(filled),'laterColumns',len(columns),'overflow',overflow)
def main():
    example(4,1600,410);example(6,4096,700)
    checks=0
    for L in [4,6]:
        for n in range(64,341*L+1):
            for overlap in range(2,255):
                # Every nonzero lane owns exactly stride ends, and all of
                # those ends together occupy at most stride buffer columns.
                s,w=layout(n,L,overlap)
                assert s<=341
                # If the new overlap shrinks, lane zero can only lose ends.
                assert w<=layout(n,L,overlap+1)[1]
                checks+=1
    print('checked adjacent overlap bounds',checks)
if __name__=='__main__':main()

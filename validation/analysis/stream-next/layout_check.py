"""Check every possible log layout and representative multi-block lengths."""
lanes=6
capacity=4096
layouts=0
for h in range(64):
    for n in range(capacity+1):
        stride=max(n-h,0)//lanes
        width=n-(lanes-1)*stride
        assert (lanes-1)*stride+width==n
        assert width>=stride>=0
        if stride==0:
            assert width==n
        else:
            # The earliest lane covering a byte owns it. In lane i>0 its
            # first owned step is width-stride, so h prior bytes fit.
            assert width-stride>=h
        layouts+=1
print('all layouts checked',layouts)

splits=0
extra_blocks=0
for balanced in (False, True):
    for h in range(64):
        lengths={0,1,63,64,65,383,384,385}
        for count in [1,2,3,4,24]:
            for extra in [-1,0,1]:
                lengths.add(count*capacity+extra)
                lengths.add(capacity+(count-1)*(capacity-h)+extra)
        for n in sorted(lengths):
            start=0
            begin=0
            blocks=0
            while begin<n:
                start=max(0,begin-h)
                remaining=n-begin
                limit=capacity-(begin-start)
                take=min(limit,(remaining+(h if balanced else 0))//2) if remaining>limit else remaining
                end=begin+take
                assert 0<take<=remaining and end-start<=capacity
                assert start==0 or begin-start==h
                begin=end
                blocks+=1
            assert begin==n
            minimum=0 if n==0 else 1+max(0,n-capacity+capacity-h-1)//(capacity-h)
            extra=int(not balanced and 2*(capacity-h)<n<=2*capacity-h)
            extra_blocks+=extra
            assert blocks==minimum+extra
            splits+=1
print('multi-block lengths checked',splits)
print('nonminimal splits, original then balanced',extra_blocks,0)

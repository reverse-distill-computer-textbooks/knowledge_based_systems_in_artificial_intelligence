"""Discover bounded implications; a survivor is not a proof."""
import sys

def features(n):
    return [n%2==0, n%4==0, n%3==0, n<=4]

def counter(a,b,lo,hi):
    return next((n for n in range(lo,hi+1)
                 if features(n)[a] and not features(n)[b]),None)

def test():
    for hi in range(1,65):
        groups=[{n for n in range(1,hi+1) if p(n)} for p in
                (lambda n:n%2==0,lambda n:n%4==0,lambda n:n%3==0,lambda n:n<5)]
        for a in range(4):
            for b in range(4):
                assert counter(a,b,1,hi)==min(groups[a]-groups[b],default=None)
    assert counter(0,3,5,16)==6
    print("1024 implication checks passed")

if __name__=="__main__":
    if "--test" in sys.argv:
        test()
    else:
        for a in range(4):
            for b in range(4):
                if a!=b and any(features(n)[a] for n in range(1,5)) and counter(a,b,1,4) is None:
                    w=counter(a,b,5,16)
                    print(f"{a}->{b}: {w if w is not None else 'unrefuted'}")

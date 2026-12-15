"""Find smallest added premise sets consistent with labeled snapshots."""
import sys

def fits(rule, observed, wanted):
    return (rule & observed == rule)==wanted

def refine(base, examples):
    good=[m for m in range(8) if m&base==base
          and all(fits(m,x,y) for x,y in examples)]
    return [m for m in good if not any(k!=m and k&m==k for k in good)]

def test():
    for labels in range(256):
        examples=[(x,bool(labels>>x&1)) for x in range(8)]
        for base in range(8):
            exact=[m for m in range(8) if (m|base)==m
                   and sum(1<<x for x in range(8) if m|x==x)==labels]
            assert refine(base,examples)==exact
    assert refine(1,[(7,True),(1,False)])==[3,5]
    print("2048 full labeling checks passed")

if __name__=="__main__":
    if "--test" in sys.argv:
        test()
    else:
        print("minimal premises:",*refine(1,[(7,True),(1,False)]))

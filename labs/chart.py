from itertools import product
from sys import argv

def count(s):
    n=len(s)
    if not 1 <= n <= 12:
        raise ValueError("length must be 1..12")
    c=[[0]*(n+1) for _ in s]
    for i,x in enumerate(s):
        c[i][i+1]=int(x=="x")
    for w in range(2,n+1):
        for i in range(n-w+1):
            j=i+w
            c[i][j]=sum(c[i][k]*c[k][j] for k in range(i+1,j))
    return c[0][n]

if __name__ == "__main__":
    if argv[1:] == ["--test"]:
        for n in range(1,9):
            from math import comb
            oracle=comb(2*n-2,n-1)//n
            for s in product("xy", repeat=n):
                assert count(s)==(0 if "y" in s else oracle)
        print("passed 510 oracle cases")
    else:
        for s in ("x","xxx","xxxx","xxy"):
            print(f"{s}: {count(s)}")

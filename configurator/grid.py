import os
import re
import sys
D={}
def doc(name):
    if name not in D:
        import pymupdf
        D[name]=pymupdf.open(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'akel', name))
    return D[name]
def rows(pdf,page,tol=4,pat=None,xmin=0,xmax=1e9,ymin=0,ymax=1e9):
    w=[(( x0+x1)/2,(y0+y1)/2,t,x0) for x0,y0,x1,y1,t,*_ in doc(pdf)[page-1].get_text('words')]
    w=[a for a in w if xmin<=a[0]<=xmax and ymin<=a[1]<=ymax and (not pat or re.fullmatch(pat,a[2]))]
    w.sort(key=lambda a:(a[1],a[0]))
    out=[]
    for a in w:
        if out and abs(out[-1][0]-a[1])<=tol: out[-1][1].append(a)
        else: out.append([a[1],[a]])
    return [(round(y),sorted(l)) for y,l in out]
def show(pdf,page,**kw):
    for y,l in rows(pdf,page,**kw):
        print(y, ' '.join(f'{t}@{round(x)}' for x,_,t,_ in l))
if __name__=='__main__':
    show(sys.argv[1],int(sys.argv[2]))

import pymupdf, re, json, sys
def parse(pdf):
    d=pymupdf.open(pdf); out=[]; orphan=[]
    for pi,p in enumerate(d):
        w=p.get_text('words')
        for x0,y0,x1,y1,t,*_ in w:
            if not re.fullmatch(r'2\d{5}',t): continue
            cy=(y0+y1)/2
            line=sorted([a for a in w if abs((a[1]+a[3])/2-cy)<4.5 and x0-330<a[0]<x0],key=lambda a:a[0])
            toks=[a[4] for a in line]
            start=None
            for i,tk in enumerate(toks):
                if re.match(r'^[ВB]?А55',tk): start=i
            if start is None:
                orphan.append((pi+1,t,' '.join(toks))); continue
            seg=toks[start:]
            poles=None
            while seg and re.fullmatch(r'[34][PРp]',seg[-1]): poles=seg.pop()[0]+'P'
            name=' '.join(seg)
            m=re.match(r'^(.*?)\s+([34])\s?[PРp]$',name)
            if m: name,poles=m.group(1),m.group(2)+'P'
            cur=[tk for tk in toks[:start] if re.fullmatch(r'\d+\s?[AА]',tk)]
            out.append(dict(sku=t,name=name,poles=poles,page=pi+1,cur=cur[-1] if cur else None))
    return out,orphan
if __name__=='__main__':
    out,orphan=parse(sys.argv[1]); json.dump(out,open(sys.argv[2],'w'),ensure_ascii=False)
    print('rows',len(out),'unique sku',len({o['sku'] for o in out}),'orphans',len(orphan))
    for o in orphan: print('  ORPHAN',o)

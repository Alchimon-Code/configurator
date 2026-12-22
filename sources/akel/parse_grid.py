import pymupdf, re, json, sys
POLES={'1P','2P','3P','4P','3P+N','1P+N'}
CURVES={'B','C','D','Z','K','L'}
def grid(pdf, page):
    p=pymupdf.open(pdf)[page-1]
    w=[(x0,y0,x1,y1,t) for x0,y0,x1,y1,t,*_ in p.get_text('words')]
    ins=[a for a in w if a[4]=='In']
    out=[]; tables=[]
    for i in ins:
        xi,yi=i[0],i[1]
        hdr=[a for a in w if a[4] in CURVES and abs(a[1]-yi)<5 and xi<a[0]<xi+300]
        hdr.sort()
        if not hdr: continue
        pl=[a for a in w if a[4] in POLES and xi-90<a[0]<xi+5 and yi-45<a[1]<yi+5]
        poles=pl[-1][4] if pl else None
        below=[o[1] for o in ins if o[1]>yi+30 and abs(o[0]-xi)<30]
        ymax=min(below) if below else 9999
        rows=[a for a in w if re.fullmatch(r'\d+([.,]\d+)?[AА]',a[4]) and abs((a[0]+a[2])/2-(i[0]+i[2])/2)<16 and yi<a[1]<ymax]
        n=0
        for r in rows:
            cur=r[4][:-1].replace(',','.')
            codes=[a for a in w if re.fullmatch(r'4\d{5}',a[4]) and abs(a[1]-r[1])<6 and hdr[0][0]-40<a[0]<hdr[-1][0]+60]
            for c in codes:
                cx=(c[0]+c[2])/2
                h=min(hdr,key=lambda h:abs((h[0]+h[2])/2-cx))
                if abs((h[0]+h[2])/2-cx)>45: continue
                out.append(dict(page=page,poles=poles,curve=h[4],cur=float(cur),sku=c[4])); n+=1
        tables.append((poles,''.join(h[4] for h in hdr),len(rows),n))
    return out,tables
if __name__=='__main__':
    pdf=sys.argv[1]; pages=list(map(int,sys.argv[2].split(',')))
    allo=[]
    for pg in pages:
        o,t=grid(pdf,pg); print(pg,t); allo+=o
    json.dump(allo,open(sys.argv[3],'w'))
    print(len(allo))

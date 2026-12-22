import pymupdf, re, json
d=pymupdf.open('aksol_10.2026.pdf')
series={7:'DC',12:'UC',18:'N',19:'H',20:'L'}
out=[]
for pg,s in series.items():
    for t in d[pg-1].find_tables().tables:
        rows=t.extract()
        poles=rows[0][0].split()[0]
        hdr=[c for c in rows[1] if c]
        curves=hdr[1:-1]
        for r in rows[2:]:
            cells=[c.strip() for c in r if c and c.strip()]
            if not cells: continue
            cur=cells[0]
            codes=[c for c in cells if re.fullmatch(r'\d{6}',c)]
            if not cur.endswith('A') and not cur.endswith('А'): continue
            assert len(codes)==len(curves),(pg,poles,r,curves)
            for cv,code in zip(curves,codes):
                out.append(dict(series=s,poles=poles,curve=cv,cur=int(cur[:-1]),sku=code,page=pg))
json.dump(out,open('aksol_mcb.json','w'),ensure_ascii=False)
from collections import Counter
print(len(out), Counter((o['series']) for o in out))
dup=[k for k,v in Counter(o['sku'] for o in out).items() if v>1]
print('dups',dup[:20])

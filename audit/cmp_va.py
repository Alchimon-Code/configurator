import json, re, sys
import os
sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),'..','sources','akel'))
from vanorm import norm
exec(open('user_va55.py').read())
rows=json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'..','sources','akel','va_12.json')))
RX=re.compile(r'^ВА55(?:-(\d\d)(\(690В\))?-?)?(203|204|603|604|1603|1604)(ТМД|ТМ|МР|ВН|ЭМР|ЭДМ5Е|ЭДМ6Е|ЭБМ|ЭБ|ЭГ|ЭЦМ|РМП|ЭМ)(\d+)(/МАК)?-?(С3|С|В)-?РRО$')
cat={}; bad=[]
for r in rows:
    n=norm(r['name'])
    if n.startswith('ВА55-РRО'): continue
    m=RX.match(n)
    if not m: bad.append((r['sku'],r['name'],r['page'])); continue
    icu,v,code,trip,cur,mak,mnt=m.groups()
    k=(icu,code,trip,bool(mak),int(cur),mnt)
    cat.setdefault(k,{}).setdefault(r['sku'],set()).add(r['page'])
print('catalog keys',len(cat),'unparsed',len(bad))
for b in bad: print('  UNPARSED',b)
bysku={}
for k,v in cat.items():
    for s,p in v.items(): bysku.setdefault(s,[]).append((k,sorted(p)))
def ukey(d):
    f={'250AF':('203','204'),'630AF':('603','604'),'1600AF':('1603','1604')}[d['frame']]
    code=f[0] if d['poles']=='3P' else f[1]
    trip=d['trip']; mak=trip.endswith('/МАК'); trip=trip.split('/')[0]
    trip={'TM':'ТМ','MP':'МР'}.get(trip,trip)
    return (None if d['icu']=='—' else d['icu'], code, trip, mak, d['cur'], {'C':'С','C3':'С3','B':'В'}[d['mount']])
ok=0; wrong=[]
U=set()
for d in D:
    k=ukey(d); U.add(k)
    if d['sku'] in cat.get(k,{}): ok+=1
    else: wrong.append((d,k,bysku.get(d['sku']),cat.get(k)))
print('user positions',len(D),'confirmed',ok,'NOT confirmed',len(wrong))
for d,k,s,c in wrong:
    print(' WRONG',d['frame'],d['icu'],d['poles'],d['trip'],d['cur'],d['mount'],'user_sku',d['sku'],'| sku belongs to',s,'| catalog sku for this item',c)
missing=[k for k in cat if k not in U]
print('catalog items missing from user:',len(missing))
for k in sorted(missing,key=str): print('  ',k,{s:sorted(p) for s,p in cat[k].items()})
multi={k:v for k,v in cat.items() if len(v)>1}
print('keys with >1 sku in catalog:',len(multi))
for k,v in multi.items(): print('  ',k,{s:sorted(p) for s,p in v.items()})
json.dump([[list(k),{s:sorted(p) for s,p in v.items()}] for k,v in cat.items()],open('va_catalog_keys.json','w'),ensure_ascii=False)

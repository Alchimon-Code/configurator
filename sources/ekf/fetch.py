import json, urllib.request, urllib.parse, concurrent.futures as cf, sys
def q(s):
    u='https://api.ekfgroup.com/ekfgroup/search?'+urllib.parse.urlencode({'search':s})
    req=urllib.request.Request(u,headers={'User-Agent':'Mozilla/5.0'})
    for a in range(3):
        try:
            return json.load(urllib.request.urlopen(req,timeout=60))['products']['products']
        except Exception as e:
            err=e
    return {'error':str(err)}
def run(s):
    r=q(s)
    if isinstance(r,dict): return s,r
    ex=[p for p in r if p['vendor_code'].lower()==s.lower()]
    if ex:
        p=ex[0]; return s,dict(vendor_code=p['vendor_code'],name=p['name'],status=p.get('status'),price=p.get('price'),slug=p.get('slug'))
    return s,dict(nomatch=[(p['vendor_code'],p['name'],p.get('status')) for p in r[:6]])
L=open(sys.argv[1]).read().split()
with cf.ThreadPoolExecutor(6) as ex:
    res=dict(ex.map(run,L))
json.dump(res,open(sys.argv[2],'w'),ensure_ascii=False,indent=1)
for s in L:
    o=res[s]
    if 'name' in o: print(s,'|',o['vendor_code'] if o['vendor_code']!=s else '=','|',o['name'],'|',o['status'],'|',o['price'])
    else: print(s,'| NOT FOUND',o)

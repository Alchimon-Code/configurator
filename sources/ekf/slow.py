import json, time, urllib.request, urllib.error, sys, os
d=json.load(open(sys.argv[1]))
for s,o in d.items():
    p=f'pages/{s}.html'
    if os.path.exists(p) and os.path.getsize(p)>50000: continue
    if not o.get('slug'): continue
    for a in range(10):
        try:
            req=urllib.request.Request('https://ekfgroup.com/ru/catalog/products/'+o['slug'],headers={'User-Agent':'Mozilla/5.0'})
            b=urllib.request.urlopen(req,timeout=60).read()
            open(p,'wb').write(b); print(s,len(b),flush=True); break
        except urllib.error.HTTPError as e:
            print(s,'retry',a,e,flush=True); time.sleep(75)
        except Exception as e:
            print(s,'retry',a,e,flush=True); time.sleep(10)
    time.sleep(5)
print('DONE',flush=True)

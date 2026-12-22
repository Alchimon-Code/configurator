import json, urllib.request, urllib.parse, sys
for q in sys.argv[1:]:
    u='https://api.ekfgroup.com/ekfgroup/search?'+urllib.parse.urlencode({'search':q})
    r=json.load(urllib.request.urlopen(urllib.request.Request(u,headers={'User-Agent':'Mozilla/5.0'}),timeout=60))['products']['products']
    print('==',q,len(r))
    for p in r[:12]: print('  ',p['vendor_code'],'|',p['name'],'|',p.get('status'),'|',p.get('price'))

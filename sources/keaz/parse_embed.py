import re,html,json
def grab(s,var):
    out=[]
    for m in re.finditer(r'ng-init="\s*'+var+r' = ',s):
        start=m.end(); end=s.find('"',start)
        raw=html.unescape(s[start:end]).strip()
        try: obj,_=json.JSONDecoder().raw_decode(raw); out.append(obj)
        except Exception as e: out.append(('ERR',str(e),raw[:200]))
    return out
res={}
for sku in open('skus.txt').read().split():
    s=open(f'pages/{sku}.html').read()
    p=grab(s,'product'); ps=grab(s,'products')
    p=p[0] if p else {}
    rel=[]
    for lst in ps:
        if isinstance(lst,list):
            rel+= [dict(a=str(x.get('article')),n=x.get('title') or x.get('name'),n2=x.get('name'),cat=x.get('product_category_id')) for x in lst]
    res[sku]=dict(article=p.get('article'),name=p.get('name'),title=p.get('title'),price=p.get('price'),base=p.get('basePriceNotFormatted'),
        replace=p.get('productReplace'),deleted=p.get('isDeleted'),close=(p.get('close') or {}).get('isClose'),access=p.get('accessToBuy'),
        cat=p.get('product_category_id'),parent=p.get('parent_category_id'),related=rel)
json.dump(res,open('keaz_embed.json','w'),ensure_ascii=False,indent=1)
for k,v in res.items():
    print(k,'|',v['title'],'|',v['base'],'| repl',v['replace'] and v['replace'].get('id'),'del',v['deleted'],'close',v['close'],'| rel',len(v['related']))

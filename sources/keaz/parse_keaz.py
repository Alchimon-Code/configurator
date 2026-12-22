import re, html, json
def clean(x):
    x=re.sub(r'<div class="tooltip.*?</p></div></div></div>','',x,flags=re.S)
    x=re.sub(r'<[^>]+>',' ',x)
    return re.sub(r'\s+',' ',html.unescape(x)).strip()
out={}
for sku in open('skus.txt').read().split():
    s=open(f'pages/{sku}.html').read()
    m=re.search(r'<h1 class="product-card-information__product-name">(.*?)</h1>',s,re.S)
    name=clean(m.group(1)) if m else None
    specs={}
    for m in re.finditer(r'<div class="characteristic-with-dashed__name">(.*?)</div>\s*<div class="characteristic-with-dashed__dashed"></div>\s*<div class="characteristic-with-dashed__value">(.*?)</div>\s*(?=<div class="characteristic-with-dashed__item"|</div>|<div class="tooltip)',s,re.S):
        k=clean(m.group(1)).rstrip(':').strip(); v=clean(m.group(2))
        specs.setdefault(k,v)
    d=re.search(r'<p class="product-card-additionally__text">(.*?)</p>',s,re.S)
    desc=clean(d.group(1))[:300] if d else ''
    out[sku]=dict(name=name,specs=specs,desc=desc,url=f'https://keaz.ru/catalog/product/{sku}')
json.dump(out,open('keaz.json','w'),ensure_ascii=False,indent=1)
keys=['Номинальный ток In (А)','Количество полюсов','Номинальный ток (А)','Номинальный рабочий ток Ie (А)','Характеристика срабатывания','Тип расцепителя','Род тока','Номинальное напряжение катушки управления (В)','Номинальный отключающий дифференциальный ток (мА)']
for sku,o in out.items():
    print(sku,'|',o['name'],'|',{k:v for k,v in o['specs'].items() if any(t in k for t in ['ток','олюс','арактеристик','расцепител','катушк','апряжение пер','кА','отключающ','Габарит','Серия','Исполнение'])})

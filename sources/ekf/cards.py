import re,json,os,html
exec(open('txt.py').read().split('if __name__')[0])
def arts(seg): return re.findall(r'Артикул:\s*\n\s*(\S+)',seg)
def section(t,name,stops):
    m=re.search(r'\n\s*'+name+r'\s*\n',t)
    if not m: return []
    end=len(t)
    for s in stops:
        n=re.search(r'\n\s*'+s+r'\s*\n',t[m.end():])
        if n: end=min(end,m.end()+n.start())
    return arts(t[m.end():end])
def spec(t,key):
    m=re.search(r'\n'+re.escape(key)+r'\s*\n\s*([^\n]+)',t)
    return m.group(1).strip() if m else None
out={}
for f in sorted(os.listdir('pages')):
    p='pages/'+f
    if os.path.getsize(p)<50000: continue
    k=f[:-5]; t=text(p)
    i=t.find('Артикул: '); j=t.find('Характеристики',i); head=t[i:j]
    d=dict(
      name=(re.search(r'\n([^\n]+)\n\s*Артикул: ',t) or [None,None])[1],
      discontinued='Товар снят с производства' in head,
      replacement=(arts(head[head.find('Новое поколение'):]) or [None])[0] if 'Новое поколение' in head else None,
      stock=('нет' if 'Нет в наличии' in head else ('есть' if 'есть в наличии' in head else None)),
      rrc=(re.search(r'Рекомендованная розничная цена\s*\n\s*([\d\s]+) ₽',head) or [None,None])[1],
      status=spec(t,'Статус'),
      acc=section(t,'Аксессуары',['С этим товаром покупают','Аналоги и похожие товары']),
      bought=section(t,'С этим товаром покупают',['Аналоги и похожие товары']),
      included=spec(t,'Дополнительные принадлежности в комплекте'),
      icu=spec(t,'Номин. отключающая способность Icu при 400 В, 50 Гц, кА') or spec(t,'Номинальная отключающая способность, кА'),
      coil=spec(t,'Номинальное напряжение питания цепи управления Us, В') or spec(t,'Номинальное напряжение катушки, В'),
    )
    out[k]=d
json.dump(out,open('cards.json','w'),ensure_ascii=False,indent=1)

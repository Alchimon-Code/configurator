"""ВА55 с расцепителями НР/ТР (каталог BА55_НР-ТР_02.2026). Вывод: va55_nrtr_items.json.
Пары «6-значный артикул → наименование ВА55-…» из текста каталога; первое вхождение."""
import re, json, pathlib
SRC = pathlib.Path(__file__).parent / 'new' / 'BА55_НР-ТР_02.2026-с.txt'
OUT = pathlib.Path(__file__).parent / 'va55_nrtr_items.json'
RX = re.compile(r'^ВА55-(\d+)-(\d+)([34])(НР|ТР|ЭБ)(\d+)-С$')
tok = [x.strip() for x in SRC.read_text(encoding='utf-8', errors='replace').split('\n')
       if x.strip() and not x.startswith('=== PAGE')]
items, seen, bad = [], set(), []
for i in range(len(tok) - 1):
    if not re.fullmatch(r'\d{6}', tok[i]) or not tok[i + 1].startswith('ВА55'):
        continue
    s, name = tok[i], tok[i + 1].split(' ')[0].strip()
    if s in seen:
        continue
    seen.add(s)
    m = RX.match(name)
    if not m:
        bad.append((s, name)); continue
    icu, _, poles, trip, cur = m.groups()
    items.append(dict(s=s, n=name, icu=int(icu), poles=int(poles), trip=trip, cur=int(cur), src=SRC.name))
json.dump({'items': items, 'bad': bad}, open(OUT, 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
print('items', len(items), 'bad', len(bad), bad[:5])

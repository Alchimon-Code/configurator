"""Комплектации шкафов Провенто из технического каталога 2026 (katalog_komplete_2026.pdf).

Таблицы «1 уровень комплектации» (стр. ~120–262): строка «Наименование  Артикул  Шт.  Кол-во в упаковке».
Артикулы сверяются с прайсом (price_items.json) точно; строки без артикула в прайсе пропускаются.
Связь: рама/корпус на той же странице (строка «Рама ...», «Коробка ...», «Корпус ...» или «Артикул: X»)
-> комплектующие страницы. Для рам MF комплектующие с размерами в коде должны совпасть по размерам
(правила см. data_provento._compat). Результат: kits.json — {корпус: [{s, n, q}]}.
Запуск: python3 kits.py  (читает pages.json из cat/ — текст каталога по страницам).
"""
import json
import os
import re

HERE = os.path.dirname(os.path.abspath(__file__))
PAGES = os.path.join(HERE, 'cat', 'pages.json')
PRICE = os.path.join(HERE, 'price_items.json')
OUT = os.path.join(HERE, 'kits.json')

_CYR2LAT = str.maketrans('АВСЕНКМОРТХавсенкмортх', 'ABCEHKMOPTXabcehkmoptx')


def norm(a):
    return a.translate(_CYR2LAT).replace('\u00a0', ' ').strip()


LINE = re.compile(r'^(?P<name>.+?)\s+(?P<code>[A-ZА-Я][A-ZА-Я0-9]{0,5}(?:\s[^\s]+)*?)\s+(?P<q>\d{1,3})\s+(?P<pk>\d{1,3})$')
FRAME_NAME = re.compile(r'^(Рама|Коробка|Корпус|Шкаф)\b')
ART_LINE = re.compile(r'Артикул:\s*([A-ZА-Я][A-ZА-Я0-9]{0,5}\s+\d[\d.]*)')


def main():
    pages = json.load(open(PAGES, encoding='utf-8'))
    price = json.load(open(PRICE, encoding='utf-8'))
    names = {}
    for r in price:
        names.setdefault(r['art'], r['name'])
    NORM = {}
    for a in names:
        NORM.setdefault(norm(a), a)
    # строки каталога приводим к артикулам прайса через нормализацию алфавита
    def canon(code):
        return NORM.get(norm(code))
    kits = {}
    for pg in sorted(pages, key=int):
        if not (40 <= int(pg) <= 262):
            continue
        comps, frames = [], set()
        for line in pages[pg].split('\n'):
            line = line.strip()
            m = LINE.match(line)
            if not m:
                continue
            code = canon(m.group('code').strip())
            name = m.group('name').strip()
            if code is None:
                continue
            comps.append({'s': code, 'n': names[code], 'q': int(m.group('q'))})
            if FRAME_NAME.match(name):
                frames.add(code)
        for a in ART_LINE.findall(pages[pg]):
            a = re.sub(r'\s+', ' ', a).strip()
            if a in names:
                frames.add(a)
        if not frames or not comps:
            continue
        for f in frames:
            lst = kits.setdefault(f, {})
            for c in comps:
                if c['s'] != f:
                    lst.setdefault(c['s'], c)
    # блоки «Состав изделия»: «Артикул Наименование Кол-во», позиции переносятся на несколько строк, кол-во — «N шт.»
    arts = sorted(names, key=len, reverse=True)
    QTY = re.compile(r'(\d+)\s*шт\.?$')
    for pg in sorted(pages, key=int):
        if not (40 <= int(pg) <= 262):
            continue
        t = pages[pg]
        if 'Артикул Наименование Кол-во' not in t:
            continue
        seg = t[t.index('Артикул Наименование Кол-во') + len('Артикул Наименование Кол-во'):]
        items, cur = [], None
        for raw in seg.split('\n')[:40]:
            ln = raw.strip()
            if not ln:
                continue
            if ln.startswith(('Характеристики', 'Наименование Значение', 'Состав изделия')):
                break
            code = next((a for a in arts if norm(ln) == norm(a) or norm(ln).startswith(norm(a) + ' ')), None)
            if code and (cur is None or cur.get('q') is not None):
                if cur:
                    items.append(cur)
                cur = {'s': code, 'n': ln[len(code):].strip(), 'q': None}
            elif cur is not None and cur.get('q') is None:
                cur['n'] = (cur['n'] + ' ' + ln).strip()
            m = QTY.search(ln)
            if m and cur is not None and cur.get('q') is None:
                cur['q'] = int(m.group(1))
        if cur:
            items.append(cur)
        items = [i for i in items if i.get('q') and i['s'] in names]
        if len(items) < 2:
            continue
        box = next((i['s'] for i in items if FRAME_NAME.match(names[i['s']])), None)
        if not box:
            continue
        lst = kits.setdefault(box, {})
        for i in items:
            if i['s'] != box:
                lst.setdefault(i['s'], {'s': i['s'], 'n': names[i['s']], 'q': i['q']})
    out = {f: list(v.values()) for f, v in kits.items()}
    json.dump({'page_range': '40-262', 'kits': out}, open(OUT, 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
    print('корпусов с комплектацией:', len(out), 'связей:', sum(len(v) for v in out.values()))


if __name__ == '__main__':
    main()

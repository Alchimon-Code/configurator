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

LINE = re.compile(r'^(?P<name>.+?)\s+(?P<code>[A-ZА-Я][A-ZА-Я0-9]{0,5}(?:\s[^\s]+)*?)\s+(?P<q>\d{1,3})\s+(?P<pk>\d{1,3})$')
FRAME_NAME = re.compile(r'^(Рама|Коробка|Корпус|Шкаф)\b')
ART_LINE = re.compile(r'Артикул:\s*([A-ZА-Я][A-ZА-Я0-9]{0,5}\s+\d[\d.]*)')


def main():
    pages = json.load(open(PAGES, encoding='utf-8'))
    price = json.load(open(PRICE, encoding='utf-8'))
    names = {}
    for r in price:
        names.setdefault(r['art'], r['name'])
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
            code = m.group('code').strip()
            name = m.group('name').strip()
            if code not in names:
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
    out = {f: list(v.values()) for f, v in kits.items()}
    json.dump({'page_range': '40-262', 'kits': out}, open(OUT, 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
    print('корпусов с комплектацией:', len(out), 'связей:', sum(len(v) for v in out.values()))


if __name__ == '__main__':
    main()

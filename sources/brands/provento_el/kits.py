"""Комплектации шкафов Провенто из технического каталога 2026 (katalog_komplete_2026.pdf).

Источник: cat/pages.json — текст каталога по страницам PDF (pypdfium2).
Два вида таблиц:
  1) «1 уровень комплектации»: строки «Наименование  Артикул  Шт.  Кол-во в упаковке»;
  2) блоки «Артикул Наименование Кол-во» (состав изделия, позиции переносятся на несколько строк, «N шт.»).
Артикулы каталога приводятся к артикулам прайса (price_items.json) через нормализацию кириллица/латиница;
позиции, которых нет в прайсе, пропускаются.
Выход kits.json:
  kits:    {рама/коробка из прайса: [{s, n, q}]}  — комплектующие из прайса, которые каталог указывает к ней;
  anchors: {готовое исполнение каталога (есть не во всех прайсах): {page, h, w, d, comps}}.
Размеры исполнения — код × 10 мм. Детали с размерным правилом (дверь, панели, цоколь) отбираются по размерам.
"""
import json
import os
import re

HERE = os.path.dirname(os.path.abspath(__file__))
PAGES = os.path.join(HERE, 'cat', 'pages.json')
PRICE = os.path.join(HERE, 'price_items.json')
OUT = os.path.join(HERE, 'kits.json')
PAGE_MIN, PAGE_MAX = 40, 262

_CYR2LAT = str.maketrans('АВСЕНКМОРТХавсенкмортх', 'ABCEHKMOPTXabcehkmoptx')
LINE = re.compile(r'^(?P<name>.+?)\s+(?P<code>[A-ZА-Я][A-ZА-Я0-9]{0,5}(?:\s[^\s]+)*?)\s+(?P<q>\d{1,3})\s+(?P<pk>\d{1,3})$')
FRAME_NAME = re.compile(r'^(Рама|Коробка|Корпус|Шкаф)\b')
ANCH = re.compile(r'Артикул:\s*([A-ZА-Я]{2,5})\s+(\d{2,3})\.(\d{2,3})\.(\d{2,3})')
CODE3 = re.compile(r'^[A-ZА-Я]+ \d{2,3}\.\d{2,3}\.\d{2,3}$')
CODE2 = re.compile(r'^(?:[A-ZА-Я]+ )?(\d{1,3})\.(\d{1,3})')
QTY = re.compile(r'(\d+)\s*шт\.?$')
DOOR = re.compile(r'^Дверь')
BACK = re.compile(r'^Панель задняя|^Панель монтажная')
SIDE = re.compile(r'^Панель боковая|^Панель телекоммуникационная боковая')
BASE_FR = re.compile(r'^Передние и задние элементы цоколя')
BASE_SD = re.compile(r'^Боковые элементы цоколя')


def norm(a):
    return a.translate(_CYR2LAT).replace('\u00a0', ' ').strip()


def fits(name, code, dims):
    """Деталь с размерным правилом подходит, если размеры в коде совпадают с корпусом (мм)."""
    m = CODE2.match(code)
    if not m or CODE3.match(code):
        return True
    H, W, D = dims
    a, b = int(m.group(1)) * 10, int(m.group(2)) * 10
    if DOOR.match(name) or BACK.match(name):
        return a == H and b == W
    if SIDE.match(name):
        return a == H and b == D
    if BASE_FR.match(name):
        return a == W
    if BASE_SD.match(name):
        return b == D
    return True


def parse_state_block(text, names, arts):
    """Блок «Артикул Наименование Кол-во»: возвращает [{s, n, q}] только для артикулов из прайса."""
    head = 'Артикул Наименование Кол-во'
    if head not in text:
        return []
    seg = text[text.index(head) + len(head):]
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
    return [i for i in items if i.get('q') and i['s'] in names]


def main():
    pages = json.load(open(PAGES, encoding='utf-8'))
    price = json.load(open(PRICE, encoding='utf-8'))
    names = {}
    for r in price:
        names.setdefault(r['art'], r['name'])
    NORM = {}
    for a in names:
        NORM.setdefault(norm(a), a)

    def canon(code):
        return NORM.get(norm(code))

    arts = sorted(names, key=len, reverse=True)
    kits = {}
    pg_list = [pg for pg in sorted(pages, key=int) if PAGE_MIN <= int(pg) <= PAGE_MAX]

    # 1) таблицы «1 уровень комплектации» и блоки «Состав изделия» для рам и коробок из прайса
    for pg in pg_list:
        text = pages[pg]
        comps, frames = [], set()
        for line in text.split('\n'):
            m = LINE.match(line.strip())
            if not m:
                continue
            code = canon(m.group('code').strip())
            if code is None:
                continue
            comps.append({'s': code, 'n': names[code], 'q': int(m.group('q'))})
            if FRAME_NAME.match(m.group('name').strip()):
                frames.add(code)
        for a in re.findall(r'Артикул:\s*([A-ZА-Я][A-ZА-Я0-9]{0,5}\s+\d[\d.]*)', text):
            a = canon(re.sub(r'\s+', ' ', a).strip())
            if a:
                frames.add(a)
        if frames and comps:
            for f in frames:
                lst = kits.setdefault(f, {})
                for c in comps:
                    if c['s'] != f and not CODE3.match(c['s']):
                        lst.setdefault(c['s'], c)
        items = parse_state_block(text, names, arts)
        if len(items) >= 2:
            box = next((i['s'] for i in items if FRAME_NAME.match(names[i['s']])), None)
            if box:
                lst = kits.setdefault(box, {})
                for i in items:
                    if i['s'] != box:
                        lst.setdefault(i['s'], {'s': i['s'], 'n': names[i['s']], 'q': i['q']})

    # 2) готовые исполнения каталога (нет в прайсе): AMFP 200.80.40, LMFI 200.60.60, LMBS 15.15.08…
    anchors = {}
    for pg in pg_list:
        text = pages[pg]
        found = []
        for m in ANCH.finditer(text):
            base = f"{m.group(1)} {m.group(2)}.{m.group(3)}.{m.group(4)}"
            if base in names or base in found:
                continue
            found.append(base)
        if not found:
            continue
        comps = {}
        for line in text.split('\n'):
            m = LINE.match(line.strip())
            if not m:
                continue
            code = canon(m.group('code').strip())
            if code and not CODE3.match(code):
                comps.setdefault(code, {'s': code, 'n': names[code], 'q': int(m.group('q'))})
        for i in parse_state_block(text, names, arts):
            if not CODE3.match(i['s']):
                comps.setdefault(i['s'], i)
        for base in found:
            mm = re.match(r'.*?(\d{2,3})\.(\d{2,3})\.(\d{2,3})$', base)
            dims = (int(mm.group(1)) * 10, int(mm.group(2)) * 10, int(mm.group(3)) * 10)
            mine = [c for c in comps.values() if fits(c['n'], c['s'], dims)]
            anchors.setdefault(base, {'page': int(pg), 'h': dims[0], 'w': dims[1], 'd': dims[2], 'comps': {}})
            for c in mine:
                anchors[base]['comps'].setdefault(c['s'], c)

    out = {f: list(v.values()) for f, v in kits.items()}
    anch = {b: {'page': v['page'], 'h': v['h'], 'w': v['w'], 'd': v['d'], 'comps': list(v['comps'].values())}
            for b, v in anchors.items()}
    json.dump({'page_range': f'{PAGE_MIN}-{PAGE_MAX}', 'kits': out, 'anchors': anch},
              open(OUT, 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
    print('рам/коробок с комплектацией:', len(out), 'связей:', sum(len(v) for v in out.values()),
          '| готовых исполнений каталога:', len(anch), 'с комплектующими:', sum(1 for v in anch.values() if v['comps']))


if __name__ == '__main__':
    main()

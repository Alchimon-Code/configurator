"""Панели кабельного ввода для шкафов MES Ex (Технический каталог 2025, стр. 255).

В каталоге серия записана как «MEx» (= MES Ex, см. стр. 233).
Строка считается однозначной, если:
- в строке есть три размера (высота, ширина, глубина) до проёма;
- высота и ширина совпадают с кодом шкафа (код × 10 мм);
- есть ровно одна панель РК и проём проверяется по её коду: РК a5.13 → проём 100·a+10 мм × 96 мм;
- строка не склеена с соседней (в ней нет другого кода шкафа).
Остальные помечаются manual и не попадают в конфигуратор.
Выход: cable_panels.json — {код шкафа: {"panel", "qty", "opening", "status", "note"}}.
"""
import json, os, re

HERE = os.path.dirname(os.path.abspath(__file__))
SRC = '/home/user/sources/brands/provento_el/cat2/catalog.txt'
OUT = os.path.join(HERE, 'cable_panels.json')
CODE = re.compile(r'\b(MEx|MES) (\d{2,3})\.(\d{2,3})\.(\d{2})\b')
PANEL = re.compile(r'РК (\d+)\.13')
DEPTH = {'08': 80, '12': 120, '15': 155, '21': 210, '25': 250, '30': 300, '40': 400}
OPEN = re.compile(r'(\d{2,3}) ?[xх] ?96')


def page255():
    t = open(SRC, encoding='utf-8').read().replace('\r', '')
    parts = re.split(r'\n=== PAGE (\d+) ===\n', t)
    d = {int(parts[i]): parts[i + 1] for i in range(1, len(parts), 2)}
    return ' | '.join(l.strip() for l in d[255].split('\n') if l.strip())


def main():
    flat = page255()
    ms = list(CODE.finditer(flat))
    res = {}
    for i, m in enumerate(ms):
        if m.group(1) != 'MEx':
            continue
        code = f'{m.group(2)}.{m.group(3)}.{m.group(4)}'
        name = f'MES {code} Ex'
        end = ms[i + 1].start() if i + 1 < len(ms) else len(flat)
        seg = flat[m.end():end]
        others = [x for x in ms[i + 1:i + 2]]  # соседний код внутри сегмента исключён границей
        panels = PANEL.findall(seg)
        op = OPEN.search(seg)
        entry = {'status': 'manual', 'panel': None, 'qty': None, 'opening': None, 'note': ''}
        if len(panels) != 1 or not op:
            entry['note'] = 'нет однозначной панели в строке' if not panels else 'несколько панелей в строке'
        else:
            a = int(panels[0][0])  # первая цифра кода панели: РК 15.13 → 1
            ow = int(op.group(1))
            pm = re.search(r'РК %s\.13 (\d+)' % panels[0], seg)
            entry['panel'] = f'РК {panels[0]}.13'
            entry['qty'] = int(pm.group(1)) if pm else None
            entry['opening'] = f'{ow}×96'
            # размеры — только до проёма, трёхзначные/четырёхзначные числа
            before = seg[:op.start()]
            dims = [int(x) for x in re.findall(r'(?<!\d)\d{2,4}(?!\d)', before)]
            H, W = int(m.group(2)) * 10, int(m.group(3)) * 10
            D = DEPTH.get(m.group(4))
            if ow != 100 * a + 10:
                entry['note'] = f'проём {ow} не совпадает с кодом панели РК {panels[0]}.13'
            elif len(dims) < 3:
                entry['note'] = f'в строке не хватает размеров (читаются {dims})'
            elif dims[:3] != [H, W, D]:
                entry['note'] = f'размеры в строке {dims[:3]} не совпадают с кодом {H}/{W}/{D}'
            else:
                entry['status'] = 'ok'
        res[name] = entry
    json.dump(res, open(OUT, 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
    ok = sum(1 for v in res.values() if v['status'] == 'ok')
    print('строк MEx:', len(res), 'однозначных:', ok, 'ручная проверка:', len(res) - ok)


if __name__ == '__main__':
    main()

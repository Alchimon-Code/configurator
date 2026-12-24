"""Совместимость серии IF (Технический каталог Провенто 2025, стр. 122–124).

Таблица строк: рама IF H.W.D идёт в том же порядке, что и её комплектующие в колонках.
Правило размеров подтверждается по каждой строке:
- обзорная/глухая/перфорированная дверь: D H.W (IV / I / IP)
- панель потолочная: R W.D (I / IK / IP)
- рейки 19": IG U (2 шт.), U берётся из колонки по высоте
- боковые панели: SP H.D (I, 2 шт.)
Выход: if_compat.json — {код рамы: [{r, s, n}, ...]}.
"""
import json, os, re, sys

HERE = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.join(HERE, '..', '..', '..', '..', 'sources', 'brands', 'provento_el', 'cat2', 'catalog.txt')
if not os.path.exists(SRC):
    SRC = '/home/user/sources/brands/provento_el/cat2/catalog.txt'
OUT = os.path.join(HERE, 'if_compat.json')

CODE = re.compile(r'^([A-Z]{1,4}) (\d+(?:\.\d+)?)(?: ([A-Z]{1,2}))?(?: ([\d,]+))?$')


def pages(text):
    parts = re.split(r'\n=== PAGE (\d+) ===\n', text.replace('\r', ''))
    return {int(parts[i]): parts[i + 1] for i in range(1, len(parts), 2)}


def block_codes(lines, prefix):
    """Список кодов с префиксом из текста страницы (порядок строк сохраняется)."""
    out = []
    for ln in lines:
        m = CODE.match(ln.strip())
        if m and m.group(1) == prefix:
            out.append((m.group(1), m.group(2), m.group(3)))
    return out


def main():
    d = pages(open(SRC, encoding='utf-8').read())
    p122 = d[122].split('\n')
    p123 = d[123].split('\n')
    p124 = d.get(124, '').split('\n')

    frames = []
    for ln in p122:
        m = re.match(r'^IF (\d+)\.(\d+)\.(\d+) ([\d,]+)$', ln.strip())
        if m:
            frames.append((m.group(1), m.group(2), m.group(3)))
    print('рамы:', len(frames))

    # двери: три блока по 24 строки (IV, I, IP), порядок строк = порядок рам
    doors = {'IV': [], 'I': [], 'IP': []}
    cur = None
    for i, ln in enumerate(p122):
        s = ln.strip()
        if s.startswith('Код'):
            ctx = ' '.join(p122[i:i + 3])
            if 'обзорной' in ctx:
                cur = 'IV'
            elif 'глухой' in ctx:
                cur = 'I'
            elif 'перфори' in ctx:
                cur = 'IP'
        m = CODE.match(s)
        if cur and m and m.group(1) == 'D':
            doors[cur].append((m.group(2), m.group(3)))
    print('двери:', {k: len(v) for k, v in doors.items()})

    # панели R: три блока (I, IK, IP); для каждого блока 24 строки
    panels = {'I': [], 'IK': [], 'IP': []}
    for pg in (p123,):
        cur = None
        for i, ln in enumerate(pg):
            s = ln.strip()
            if s.startswith('Код панели'):
                ctx = ' '.join(pg[i:i + 3])
                cur = 'IK' if 'щет' in ctx else ('IP' if 'перфори' in ctx else 'I')
            m = CODE.match(s)
            if cur and m and m.group(1) == 'R':
                panels[cur].append((m.group(2), m.group(3)))
    print('панели R:', {k: len(v) for k, v in panels.items()})

    rails = []
    for ln in p123:
        m = CODE.match(ln.strip())
        if m and m.group(1) == 'IG':
            rails.append(m.group(2))
    print('рейки IG:', len(rails))

    sides = []
    for ln in p123 + p124:
        m = CODE.match(ln.strip())
        if m and m.group(1) == 'SP' and m.group(3) == 'I':
            sides.append(tuple(m.group(2).split('.')))
    print('боковые SP:', len(sides))

    out = {}
    bad = []
    for i, (h, w, dep) in enumerate(frames):
        fart = f'IF {h}.{w}.{dep}'
        rows = []
        for key, name in (('IV', 'Дверь обзорная'), ('I', 'Дверь глухая'), ('IP', 'Дверь перфорированная')):
            if i < len(doors[key]):
                code, _ = doors[key][i]
                if code != f'{h}.{w}':
                    bad.append((fart, key, code))
                rows.append({'r': name, 's': f'D {h}.{w} {key}', 'n': f'D {h}.{w} {key}'})
        for key, name in (('I', 'Панель потолочная'), ('IK', 'Панель потолочная с вводом'), ('IP', 'Панель потолочная перфорированная')):
            if i < len(panels[key]):
                code, _ = panels[key][i]
                rows.append({'r': name, 's': f'R {w}.{dep} {key}', 'n': f'R {w}.{dep} {key}'})
        if i < len(rails):
            rows.append({'r': 'Рейки 19"', 's': f'IG {rails[i]}', 'n': f'IG {rails[i]} (2 шт.)'})
        if i < len(sides):
            sh, sd = sides[i]
            if (sh, sd) != (h, dep):
                bad.append((fart, 'SP', f'{sh}.{sd}'))
            rows.append({'r': 'Боковая панель глухая (2 шт.)', 's': f'SP {h}.{dep} I', 'n': f'SP {h}.{dep} I (2 шт.)'})
        out[fart] = rows
    json.dump({'frames': out, 'bad': bad}, open(OUT, 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
    print('рам с комплектующими:', len(out), 'ошибок выравнивания:', len(bad))


if __name__ == '__main__':
    main()

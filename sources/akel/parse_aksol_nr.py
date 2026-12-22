"""ВА57-AKSOL НР (каталог 11.2025): таблицы «ИНФОРМАЦИЯ ДЛЯ ЗАКАЗА».
Каждая подтаблица: заголовок (габарит, Icu, полюса) → «In / Наименование» → список наименований →
«Артикул» → список артикулов в том же порядке. Пары берутся по индексу, только если количество совпало."""
import re, os, json

HERE = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.join(HERE, 'new', 'ВА57-AKSOL_НР_11.2025-с.txt')
NAME = re.compile(r'ВА57-AKSOL-(\d{2,3})-(\d)(03|04)НР(\d{1,4})-(СТ|ВЦП|ВЦЗ)')
FRAME = {'1': 125, '2': 250, '4': 400, '6': 630, '8': 800}
MOUNT = {'СТ': 'стационарный', 'ВЦП': 'втычный, переднее подключение', 'ВЦЗ': 'втычный, заднее подключение'}


def parse(path=SRC):
    t = open(path, encoding='utf-8', errors='replace').read()
    lines = t.split('\n')
    # позиции начала подтаблиц: строка «In»
    starts = [i for i, l in enumerate(lines) if l.strip() == 'In']
    starts.append(len(lines))
    out, bad = [], []
    page = 0
    page_at = {}
    for i, l in enumerate(lines):
        m = re.match(r'=== PAGE (\d+) ===', l)
        if m:
            page = int(m.group(1))
        page_at[i] = page
    for k in range(len(starts) - 1):
        a, b = starts[k], starts[k + 1]
        head_txt = '\n'.join(lines[max(0, a - 6):a])
        hm = list(re.finditer(r'(\d{2,4})AF[^\n]*?(\d+)\s*кА\s*(\d)P', head_txt))
        if not hm:
            bad.append(('нет заголовка', a)); continue
        frame_h, icu_h, poles_h = hm[-1].groups()
        seg = lines[a:b]
        seg_txt = '\n'.join(seg)
        ap = seg_txt.find('Артикул')
        if ap < 0:
            bad.append(('нет «Артикул»', a)); continue
        names_txt, arts_txt = seg_txt[:ap], seg_txt[ap:]
        names = NAME.findall(names_txt)
        full_names = [m.group(0) for m in re.finditer(r'ВА57-AKSOL-\d{2,3}-\d(?:03|04)НР\d{1,4}-(?:СТ|ВЦП|ВЦЗ)', names_txt)]
        arts = re.findall(r'(?<![\d\-])\d{6}(?![\d\-])', arts_txt)
        if len(full_names) != len(arts):
            bad.append(('не совпало', a, len(full_names), len(arts), frame_h, poles_h)); continue
        pg = page_at.get(a, 0)
        for fn, art in zip(full_names, arts):
            m = NAME.match(fn)
            icu_c, fd, pc, cur, mt = m.groups()
            frame_c = FRAME[fd]
            poles_c = '3P' if pc == '03' else '4P'
            if str(frame_c) != frame_h or poles_c != f'{poles_h}P' or str(icu_c) != icu_h:
                bad.append(('расхождение с заголовком', fn, art, frame_h, icu_h, poles_h))
            out.append(dict(s=art, n=fn, frame=frame_c, icu=int(icu_c), poles=poles_c, cur=int(cur),
                            mount=MOUNT[mt], pg=pg, src='ВА57-AKSOL_НР_11.2025-с'))
    # две позиции последней таблицы (800AF 100 кА 3P): текстовое извлечение их не отдало,
    # артикулы сверены по странице 19 каталога (рендер PDF): 803НР700 — 218153, 803НР800 — 218159
    have = {i['n'] for i in out}
    for n, art in [('ВА57-AKSOL-100-803НР700-СТ', '218153'), ('ВА57-AKSOL-100-803НР800-СТ', '218159')]:
        if n not in have:
            m = NAME.match(n); icu_c, fd, pc, cur, mt = m.groups()
            out.append(dict(s=art, n=n, frame=FRAME[fd], icu=int(icu_c), poles='3P' if pc == '03' else '4P',
                            cur=int(cur), mount=MOUNT[mt], pg=19, src='ВА57-AKSOL_НР_11.2025-с'))
    return out, bad


def accessories(path=SRC):
    """Аксессуары ВА57-AKSOL НР: строки «наименование» + 6-значный артикул (после заголовка «АКСЕССУАРОВ»)."""
    t = open(path, encoding='utf-8', errors='replace').read()
    head, tail = t.split('Контакты сигнализации состояния', 1)
    pages = re.findall(r'=== PAGE (\d+) ===', head)
    lines = tail.split('\n')
    out, name, page = [], None, int(pages[-1]) if pages else 0
    for l in lines:
        m = re.match(r'=== PAGE (\d+) ===', l)
        if m:
            page = int(m.group(1)); continue
        if re.match(r'^(КСС|КАС|ККС|КВН|КВВ|МП|РПВ|НР|РМН|РМП|ЭВ|ДМ|ЗВ)\b', l.strip()) and 'ВА57' in l:
            name = l.strip(); continue
        mm = re.fullmatch(r'\s*(\d{6})\s*', l)
        if mm and name:
            clean = re.sub(r'AK\s*-SOL', 'AKSOL', name).replace('HP', 'НР')  # артефакты извлечения текста
            out.append({'s': mm.group(1), 'n': clean, 'pg': page, 'src': 'ВА57-AKSOL_НР_11.2025-с'})
            name = None
    return out


if __name__ == '__main__':
    items, bad = parse()
    print('items', len(items), 'dup skus', len(items) - len({i['s'] for i in items}))
    print('problems', len(bad))
    acc = accessories()
    print('accessories', len(acc), 'dup', len(acc) - len({a['s'] for a in acc}))
    for a in acc[:4]: print(a)
    for b in bad[:20]: print(b)
    json.dump({'items': items, 'acc': acc}, open(os.path.join(HERE, 'aksol_nr_items.json'), 'w', encoding='utf-8'), ensure_ascii=False, indent=0)

"""ВА47 MC (BA47-MC_11.2026), коды заказа: стр. 29–33 PDF (печатн. 29–33 каталога).
Каждая строка таблицы: полное наименование → артикул (порядок в тексте PDF подтверждён по изображению).
Контакторы — наименование содержит «Контактор N P/…A/катушка»; остальное (реле MR, блоки, монтаж) — аксессуары.
Вывод: mc11_items.json  {'items': [...], 'acc': [...]}"""
import json, pathlib, re
HERE = pathlib.Path(__file__).parent
SRC = HERE / 'new' / 'BA47-MC_11.2026.txt'   # текст PDF (маркеры === PAGE n ===)
OUT = HERE / 'mc11_items.json'
pages = {}
cur = None
for line in SRC.read_text(encoding='utf-8', errors='replace').split('\n'):
    m = re.match(r'^=== PAGE (\d+) ===$', line.strip())
    if m:
        cur = int(m.group(1)); pages[cur] = []; continue
    if cur is not None and line.strip():
        pages[cur].append(line.strip())
items, acc, seen, odd = [], [], set(), []
for pi in range(28, 33):   # индекс страницы 0-based → страницы каталога 29–33 (PDF)
    L = pages.get(pi + 1, [])
    for i, x in enumerate(L):
        if not re.fullmatch(r'\d{6}', x):
            continue
        name = L[i - 1] if i > 0 else ''
        if x in seen:
            continue
        if not re.match(r'^(ВА47|ВА55|ВА57|ДК|Контактор)', name) or re.fullmatch(r'\d{6}', name):
            odd.append((pi + 1, x, name[:80])); continue
        seen.add(x)
        rec = dict(s=x, n=name, pg=pi + 1, src='BA47-MC_11.2026')
        m = re.search(r'Контактор\s+(\d)P[^/]*/(\d+)A/([^/]+)', name)
        if m and pi + 1 in (29, 30):
            rec.update(poles=int(m.group(1)), cur=int(m.group(2)), coil=m.group(3))
            items.append(rec)
        elif name.startswith('ВА47 MC-'):
            # контакторы без слова «Контактор» в наименовании (стр. 31–33): уже в сборке через mc_new, в аксессуары не включаем
            continue
        else:
            acc.append(rec)
# второй проход: стр. 31–33 — описание аксессуара переносится на несколько строк, название = блок строк между кодами
ODD_PAGES = (31, 32, 33)
for pi1 in ODD_PAGES:
    L = pages.get(pi1, [])
    start = 0
    for idx, x in enumerate(L):
        if not re.fullmatch(r'\d{6}', x):
            continue
        block = L[start:idx]
        start = idx + 1
        if x in seen or not block:
            continue
        names = [k for k, l in enumerate(block) if re.match(r'^(ВА47|ВА55|ВА57|ДК|Контактор|BA47)', l)]
        if names:
            k = names[-1]
            name = ' '.join(block[k:])
        else:
            name = ' '.join(block)
        seen.add(x)
        acc.append(dict(s=x, n=name, pg=pi1, src='BA47-MC_11.2026'))
# контакторы стр. 31 (печатн. 60–61), текстовый слой перемешивает колонки; значения сверены по изображению страницы
VERIFIED_CONTACTORS = [
    dict(s='418261', n='ВА47 MC-1260a AC100-240V 50/60Hz,DC100-220V 2НО+2НЗ Контактор 3P/1260A/AC100-240V 50/60Hz,DC100-220V', pg=31, src='BA47-MC_11.2026', poles=3, cur=1260, coil='AC100-240V/DC100-220V'),
    dict(s='477073', n='ВА47 MC-500a AC230V 50Hz 2НО+2НЗ Контактор 3P/500A/230 AC', pg=31, src='BA47-MC_11.2026', poles=3, cur=500, coil='230VAC'),
]
for rec in VERIFIED_CONTACTORS:
    if rec['s'] not in {x['s'] for x in items} | {x['s'] for x in acc}:
        items.append(rec)
json.dump({'items': items, 'acc': acc, 'odd': odd}, open(OUT, 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
print('items', len(items), 'acc', len(acc), 'odd', len(odd))
print(items[0]); print(items[-1]); print(acc[0]['n'][:80])

"""Аксессуары ВА55 НР-ТР (BА55_НР-ТР_02.2026-с.txt): пары «код → наименование» в таблицах аксессуаров.
Коды, которых нет в сборке, берутся из текста; название одинаковое на всех страницах (проверяется).
Вывод: va55_nrtr_acc_extra.json {'acc': [...]}"""
import json, pathlib, re, sys
HERE = pathlib.Path(__file__).parent
SRC = HERE / 'new' / 'BА55_НР-ТР_02.2026-с.txt'
OUT = HERE / 'va55_nrtr_acc_extra.json'
L = SRC.read_text(encoding='utf-8', errors='replace').split('\n')
pg, pgs = 0, []
for l in L:
    m = re.match(r'=== PAGE (\d+) ===', l)
    if m: pg = int(m.group(1))
    pgs.append(pg)
seen = {}
LAT = str.maketrans({'A': 'А', 'B': 'В', 'C': 'С', 'E': 'Е', 'H': 'Н', 'M': 'М', 'O': 'О', 'P': 'Р', 'T': 'Т', 'X': 'Х'})
for i, l in enumerate(L[:-1]):
    s = l.strip()
    if not re.fullmatch(r'\d{6}T?', s):
        continue
    n = L[i + 1].strip()
    if not (n and re.match(r'^[А-ЯA-Z]{2,}', n)) or n.startswith('ВА55-'):
        continue   # ВА55-… — выключатели, не аксессуары
    if s in seen:
        if seen[s]['n'] != n:
            print('CONFLICT', s, seen[s]['n'], '|', n, file=sys.stderr)
        continue
    n = ' '.join(w.translate(LAT) if re.search(r'[А-Яа-я]', w) and re.search(r'[A-Za-z]', w) else w for w in n.split())
    seen[s] = dict(s=s, n=n, pg=pgs[i], src='BА55_НР-ТР_02.2026-с')
json.dump({'acc': list(seen.values())}, open(OUT, 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
print('acc', len(seen))

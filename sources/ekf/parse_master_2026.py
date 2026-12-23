#!/usr/bin/env python3
"""EKF: позиции из мастер-каталога 2026 (№35/1, master-katalog-2026-ekf.pdf, 502 стр.).

Берём все таблицы, где есть колонка «Артикул»: каждая строка = позиция.
Колонки таблицы (кроме артикула и наименования) — параметры, пары «заголовок — значение».
Выход: ekf_master_items.json — [{sku, name, page, params: [[заголовок, значение], ...]}]
Вход: PDF в EKF_WORK (по умолчанию /home/user/sources/ekf/master_2026.pdf), скачан с
https://api.ekfgroup.com/storage/pos/master-katalog-2026-ekf.pdf
"""
import json
import os
import re
import sys

import pymupdf

HERE = os.path.dirname(os.path.abspath(__file__))
WORK = os.environ.get('EKF_WORK', '/home/user/sources/ekf')
PDF = os.path.join(WORK, 'master_2026.pdf')
OUT = os.path.join(HERE, 'ekf_master_items.json')
ART = re.compile(r'^[A-Za-z0-9][A-Za-z0-9_.\-/+]*$')


def norm(c):
    return re.sub(r'\s+', ' ', (c or '').replace('\n', ' ')).strip()


def main():
    doc = pymupdf.open(PDF)
    items = {}
    tables_found = 0
    for pno, page in enumerate(doc, start=1):
        if 'Артикул' not in page.get_text():
            continue  # страницы без артикулов пропускаем: поиск таблиц на них медленный
        print(f'стр. {pno}', file=sys.stderr, flush=True) if pno % 50 == 0 else None
        try:
            tabs = page.find_tables().tables
        except Exception:
            continue
        for t in tabs:
            rows = t.extract()
            if not rows or len(rows) < 2:
                continue
            header = [norm(c) for c in rows[0]]
            ai = next((i for i, h in enumerate(header) if h.lower().startswith('артикул')), None)
            if ai is None:
                continue
            tables_found += 1
            ni = next((i for i, h in enumerate(header) if h.lower().startswith('наименование')), None)
            for r in rows[1:]:
                if ai >= len(r):
                    continue
                sku = norm(r[ai])
                if not sku or not ART.match(sku):
                    continue
                params = []
                for i, h in enumerate(header):
                    if i in (ai, ni) or not h or i >= len(r):
                        continue
                    v = norm(r[i])
                    if v:
                        params.append([h, v])
                name = norm(r[ni]) if ni is not None and ni < len(r) else ''
                # одна позиция может встречаться на нескольких страницах — берём первую
                items.setdefault(sku, dict(sku=sku, name=name, page=pno, params=params))
    out = list(items.values())
    json.dump(out, open(OUT, 'w', encoding='utf-8'), ensure_ascii=False)
    print('таблиц с артикулом', tables_found, 'позиций', len(out), file=sys.stderr)


if __name__ == '__main__':
    main()

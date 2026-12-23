"""Артикулы корпусов и шкафов Провенто из технического каталога (ros-electric.ru, «provento ros-electric.ru.pdf»).

Код вида «MES 20.20.08 M» — артикул. Первые два числа — высота и ширина в десятках мм,
последнее — глубина в десятках мм: MES 20.20.08 → 200×200×80 мм, MED 80.100.25 → 800×1000×250 мм.
Размеры в таблицах каталога совпадают с этим правилом (проверено на нескольких страницах).

Выход: catalog_codes.json — {артикул: {"page": стр. PDF, "H": мм, "W": мм, "D": мм}}.
Пересборка: python3 catalog_codes.py <путь к PDF>  (нужен pymupdf).
"""
import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, 'catalog_codes.json')

# кириллица, которая выглядит как латиница в кодах каталога
LAT = str.maketrans({'А': 'A', 'В': 'B', 'Е': 'E', 'К': 'K', 'М': 'M', 'Н': 'H', 'О': 'O', 'Р': 'P',
                     'С': 'C', 'Т': 'T', 'Х': 'X', 'Ѕ': 'S', 'Ё': 'E', 'І': 'I'})
PAT = re.compile(r'(?<![A-ZА-Я0-9])([A-ZА-ЯЁЅІ]{2,4})\s?(\d{2,3})\.(\d{2,3})\.(\d{2,3})(\s?[A-ZА-Я]{1,2})?(?![\d.])')


def extract(texts):
    """texts — список текстов страниц. → словарь артикулов."""
    rows = {}
    for i, t in enumerate(texts):
        for m in PAT.finditer(t):
            fam = m.group(1).translate(LAT)
            h, w, d = m.group(2), m.group(3), m.group(4)
            suf = (m.group(5) or '').strip().translate(LAT)
            code = f'{fam} {h}.{w}.{d}' + (f' {suf}' if suf else '')
            if code in rows:
                continue
            rows[code] = {'page': i + 1, 'H': int(h) * 10, 'W': int(w) * 10, 'D': int(d) * 10}
    return rows


def main():
    import pymupdf
    pdf = sys.argv[1]
    doc = pymupdf.open(pdf)
    rows = extract([p.get_text() for p in doc])
    with open(OUT, 'w', encoding='utf-8') as f:
        json.dump(rows, f, ensure_ascii=False, indent=0)
    print('артикулов', len(rows))


if __name__ == '__main__':
    main()

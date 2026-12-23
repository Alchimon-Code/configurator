"""Прайс-лист Провенто (provento-electro.ru/upload/price.xlsx, лист «Прайс-лист») → price_items.json.

Строки: «Артикул | Номенклатура | Ед. изм. | Кол-во в компл. | Прежняя цена | Цена с 01.12.2026 | Примечание».
Строки без номенклатуры — заголовки разделов (1–10). Цена — «Цена с 01.12.2026», с НДС (действует с 01.12.2026).
Запуск: python3 price_parse.py <путь к price.xlsx>.
"""
import json
import os
import sys

import openpyxl

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, 'price_items.json')


def parse(path):
    wb = openpyxl.load_workbook(path, read_only=True, data_only=True)
    ws = wb['Прайс-лист']
    items, cur = [], None
    for r in list(ws.iter_rows(values_only=True))[1:]:
        art = str(r[0]).strip() if r[0] is not None else ''
        name = str(r[1]).strip() if len(r) > 1 and r[1] is not None else ''
        if art and not name:
            cur = art
            continue
        if not art or not name:
            continue
        items.append({
            'art': art, 'name': name, 'unit': r[2], 'pack': r[3],
            'old': r[4], 'new': r[5],
            'note': r[6] if len(r) > 6 else None, 'sec': cur,
        })
    return items


if __name__ == '__main__':
    items = parse(sys.argv[1])
    with open(OUT, 'w', encoding='utf-8') as f:
        json.dump(items, f, ensure_ascii=False)
    print('позиций', len(items))

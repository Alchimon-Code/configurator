"""УДТ HBSOL-M (BA47_HBSOL-M_07.2026.pdf, стр. 12 PDF = печатн. 23): таблица «Устройства дифференциального тока УДТ».
Значения сверены по изображению страницы. Колонки: УДТ AC 30 мА, УДТ AC 100 мА | модули | УДТМ (тип A) 30 мА, 100 мА.
Прочерк «–» — исполнения нет. Вывод: hbsol_udt_items.json"""
import json, pathlib
HERE = pathlib.Path(__file__).parent
OUT = HERE / 'hbsol_udt_items.json'
# (полюса, In, модули, AC30, AC100, A30 (УДТМ), A100 (УДТМ))
ROWS = [
    ('2P', 25, 3, 430573, 430579, 430522, 430527),
    ('2P', 63, 4, 430571, 430578, 430521, 430526),
    ('3P', 25, 6, 430564, None,   430513, 430517),
    ('3P', 63, 7, 430563, None,   430512, None),
    ('4P', 25, 6, 430554, 430559, 430503, 430508),
    ('4P', 63, 7, 430552, 430558, 430502, 430507),
]
items = []
for poles, cur, mods, ac30, ac100, a30, a100 in ROWS:
    for leak, typ, sku in ((30, 'AC', ac30), (100, 'AC', ac100), (30, 'A', a30), (100, 'A', a100)):
        if sku is None:
            continue
        items.append(dict(c='hbsol_udt', s=str(sku), poles=poles, cur=cur, modules=mods, leak=leak, type=typ, pg=12,
                          src='BA47_HBSOL-M_07.2026'))
json.dump({'items': items}, open(OUT, 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
print('items', len(items), sorted(i['s'] for i in items))

"""ВА47 MC-F (электромагнитные контакторы 115–800 A), каталог BA47-MC-F_07.2026, PDF стр. 14–15 (печатн. 24–25).
Таблицы «Коды заказа» проверены по изображению страницы.
FL — с электромагнитной фиксацией (винтовые клеммы, с защёлкой); F — без фиксации (винтовые клеммы).
Модели с опечатками в каталоге (150F BNE в названии указан как KUE; 225F M7 в названии FM7) записаны по колонке «Модель»."""
import json, pathlib
HERE = pathlib.Path(__file__).parent
OUT = HERE / 'mc_f_items.json'
FL = [  # модель, In, катушка, артикул
    ('115FL M7', 115, '220VAC/DC', 477100), ('115FL Z7', 115, '110VDC', 477101),
    ('150FL M7', 150, '220VAC/DC', 477102), ('150FL Z7', 150, '110VDC', 477103),
    ('185FL M7', 185, '220VAC/DC', 477104), ('185FL Z7', 185, '110VDC', 477105),
    ('225FL M7', 225, '220VAC/DC', 477106), ('225FL Z7', 225, '110VDC', 477107),
    ('265FL M7', 265, '220VAC/DC', 477108), ('265FL Z7', 265, '110VDC', 477109),
    ('330FL M7', 330, '220VAC/DC', 477110), ('330FL Z7', 330, '110VDC', 477111),
    ('400FL M7', 400, '110VDC', 477112), ('400FL Z7', 400, '110VDC', 477113),
    ('500FL M7', 500, '220VAC/DC', 477114), ('500FL Z7', 500, '110VDC', 477115),
    ('630FL M7', 630, '220VAC/DC', 477116), ('630FL Z7', 630, '110VDC', 477117),
    ('800FL M7', 800, '220VAC/DC', 477118), ('800FL Z7', 800, '110VDC', 477119),
]
F = []
for cur, codes in [(115, 477120), (150, 477124), (185, 477128), (225, 477132), (265, 477136),
                   (330, 477140), (400, 477144), (500, 477148), (630, 477152), (800, 477156)]:
    coils = [('M7', '220-230 AC'), ('MD', '220VDC'), ('KUE', '100-250 AC/DC'), ('BNE', '48-132 AC/DC')]
    if cur == 185:
        coils[1] = ('MD', '110VDC/220VDC')
    if cur == 500:
        coils[1] = ('MD', '24-60 AC/DC')
    for k, (suf, coil) in enumerate(coils):
        F.append((f'{cur}F {suf}', cur, coil, codes + k))
items = []
for model, cur, coil, sku in FL:
    items.append(dict(s=str(sku), model=f'BA47-MC-{model}', cur=cur, coil=coil, fix=True,
                      src='BA47-MC-F_07.2026', pg=14))
for model, cur, coil, sku in F:
    items.append(dict(s=str(sku), model=f'BA47-MC-{model}', cur=cur, coil=coil, fix=False,
                      src='BA47-MC-F_07.2026', pg=15))
json.dump({'items': items, 'acc': []}, open(OUT, 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
print('items', len(items), 'uniq', len({i['s'] for i in items}), items[0], items[-1])

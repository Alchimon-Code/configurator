"""MCB-SL (ВА47 MCB-SL, каталог BA47-MCB-S.pdf, стр. 9): таблица «Информация для заказа» → mcb_sl_items.json.
Раскладка колонок проверена по изображению страницы: блоки по 13 номиналов (1,2,3,4,6,10,16,20,25,32,40,50,63 А),
порядок блоков: 1P-B, 2P-B, 3P-B, 4P-B, 1P-C, 2P-C, 3P-C, 4P-C, 1P-D, 2P-D, 3P-D, 4P-D; артикулы 300001…300156 + суффикс L.
Аксессуары: стр. 9, таблица «Модель / Наименование / Артикул» (артикулы с суффиксом L)."""
import json, pathlib
HERE = pathlib.Path(__file__).parent
OUT = HERE / 'mcb_sl_items.json'
IN = [1, 2, 3, 4, 6, 10, 16, 20, 25, 32, 40, 50, 63]
BLOCKS = [(p, c) for c in 'BCD' for p in (1, 2, 3, 4)]
# порядок: B-блоки 1..4P, затем C, затем D — как в таблице (1P-B,2P-B,3P-B,4P-B,1P-C,…)
items = []
for k, (poles, curve) in enumerate(sorted(BLOCKS, key=lambda pc: ('BCD'.index(pc[1]), pc[0]))):
    for r, cur in enumerate(IN):
        sku = 300001 + 13 * k + r
        items.append(dict(s=f'{sku}L', poles=poles, curve=curve, cur=cur, icu=6, src='BA47-MCB-S.pdf', pg=5))
ACC = [
    ('400550L', 'ДК AX MCB-SL', 'Дополнительный контакт выключателей автоматических серии ВА47-MCB, 1CO/6A/240V/Чёрный'),
    ('400551L', 'ДК AL MCB-SL', 'Вспомогательный контакт аварийного срабатывания выключателей ВА47-MCB, 1CO/6A/240V/Чёрный'),
    ('400552L', 'HP SHT MCB-SL', 'Независимый расцепитель 110–415 VAC'),
    ('400553L', 'PMH UVT MCB-SL', 'Расцепитель минимального/максимального напряжения 230 VAC'),
    ('400554L', 'ДК AX+SHT MCB-SL', 'Доп. контакт + независимый расцепитель'),
    ('400555L', 'ДК AX+UVT MCB-SL', 'Доп. контакт + расцепитель мин./макс. напряжения'),
    ('400556L', 'ДК AXL MCB-SL', 'Комбинированный контакт выключателей автоматических серии ВА47-MCB'),
]
acc = [dict(s=s, n=f'{m}: {d}', src='BA47-MCB-S.pdf', pg=5) for s, m, d in ACC]
json.dump({'items': items, 'acc': acc}, open(OUT, 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
print('items', len(items), 'acc', len(acc))
print(items[0], items[12], items[13], items[-1])

"""BA55-800VAC (каталог BA55-800VAC_17.09..25): коды заказа — PDF стр. 7 и 14 (печатн. 13 и 26–27), проверено по изображениям.
Позиции «Под заказ» в каталоге артикула не имеют — не включены. Вывод: va55_800_items.json"""
import json, pathlib
HERE = pathlib.Path(__file__).parent
OUT = HERE / 'va55_800_items.json'
SRC = 'BA55-800VAC_17.09..25'
ITEMS = [
    (211155, 'BA55-800VAC-50-203HP63-C', 3, 63, 250, 50, 'НР', 7),
    (211156, 'BA55-800VAC-50-203HP250-C', 3, 250, 250, 50, 'НР', 7),
    (211157, 'BA55-800VAC-60-403HP400-C', 3, 400, 400, 60, 'НР', 7),
]
ACC = [
    (211165, 'НР BA55-800VAC 220VAC — независимый расцепитель'),
    (211166, 'КАС BA55-800VAC — вспомогательный контакт аварийной сигнализации'),
    (211167, 'КСС BA55-800VAC — вспомогательный контакт сигнализации состояния'),
    (211168, 'КВВ BA55-800VAC 250AF — изолирующие крышки выводов высокие, комплект 2 шт'),
    (211169, 'КВВ BA55-800VAC 400AF — изолирующие крышки выводов высокие, комплект 2 шт'),
]
items = [dict(s=str(s), n=n.replace('HP', 'НР').replace('-C', '-С'), poles=p, cur=c, frame=f, icu=i,
              trip=t, src=SRC, pg=pg) for s, n, p, c, f, i, t, pg in ITEMS]
acc = [dict(s=str(s), n=n, src=SRC, pg=14) for s, n in ACC]
json.dump({'items': items, 'acc': acc}, open(OUT, 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
print('items', len(items), 'acc', len(acc))

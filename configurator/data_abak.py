# -*- coding: utf-8 -*-
"""АБАК ПЛК (НИЦ «ИНКОМСИСТЕМ»): серии К2 и К3 / К3 ПАЗ."""
import json
import os

_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'abak', 'modules.json')
BRAND = 'b'

CATS_EXTRA = [
    ('b_plc', 'АБАК: контроллеры К2 и К3 (ЦПУ, питание, кроссы)'),
    ('b_io', 'АБАК: модули ввода-вывода К2 и К3'),
]


def items(add):
    if not os.path.exists(_PATH):
        return 0
    data = json.load(open(_PATH, encoding='utf-8'))
    n = 0
    for m in data.get('modules', []):
        add(BRAND, m['c'], m['s'], m['n'], m.get('a') or {},
            p=None, st=m.get('st') or 'Цена по запросу', u=m.get('u'), f=m.get('f'))
        n += 1
    return n

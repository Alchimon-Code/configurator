# -*- coding: utf-8 -*-
"""VEDA MC (drives.ru): преобразователи частоты VEDA VFD, УПП MCD/VEDASTART, опции, PLC/HMI, ИБП, мотор-редукторы."""
import gzip
import json
import os

_CAT_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'veda', 'veda_catalog.json.gz')
BRAND = 'v'

CATS_EXTRA = [
    ('v_vfd', 'VEDA MC: преобразователи частоты VEDA VFD'),
    ('v_mcd', 'VEDA MC: устройства плавного пуска VEDA MCD'),
    ('v_opt', 'VEDA MC: дроссели, фильтры и опции ПЧ/УПП'),
    ('v_plc', 'VEDA MC: контроллеры VEDA PLC и панели HMI'),
    ('v_mech', 'VEDA MC: ИБП VEDA UPS и мотор-редукторы VGM'),
]


def items(add):
    if not os.path.exists(_CAT_PATH):
        return 0
    data = json.load(gzip.open(_CAT_PATH, 'rt', encoding='utf-8'))
    n = 0
    for sku, tcode, title, price, sc, cat, url, a in data.get('rows', []):
        attrs = dict(a or {})
        if cat == 'v_vfd':
            attrs.setdefault('group', 'ПЧ')
        elif cat == 'v_mcd':
            attrs.setdefault('group', 'УПП')
        elif cat == 'v_plc':
            attrs.setdefault('group', 'HMI' if 'hmi' in title.lower() or 'панель' in title.lower() else 'ПЛК')
        elif cat == 'v_mech':
            attrs.setdefault('group', 'ИБП' if 'ибп' in title.lower() else 'Мотор-редуктор')
        else:
            attrs.setdefault('group', attrs.get('series') or 'Опции')
        st = 'Заказная' if sc == 'Z' else None
        if price is None:
            st = st or 'Цена по запросу'
        nm = title if 'VEDA' in title.upper() else f'{title}, VEDA MC'
        add(BRAND, cat, sku, nm, attrs, p=price, st=st, u=url or None, pr=tcode or None)
        n += 1
    return n

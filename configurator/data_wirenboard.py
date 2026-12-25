# -*- coding: utf-8 -*-
"""Wiren Board (wirenboard.com): контроллеры WB8/WB7, модули WBIO/WBE/RS-485, счётчики WB-MAP, датчики."""
import gzip
import json
import os
import re

_BASE = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'wirenboard')
_CAT_PATH = os.path.join(_BASE, 'wb_catalog.json.gz')
_PLC_PATH = os.path.join(_BASE, 'wb_plc_db.json')
BRAND = 'w'

CATS_EXTRA = [
    ('w_plc', 'Wiren Board: контроллеры WB8 / WB7 и модули WBE'),
    ('w_io', 'Wiren Board: модули ввода-вывода RS-485 и WBIO'),
    ('w_meas', 'Wiren Board: счётчики WB-MAP, датчики, БП и шлюзы'),
]


def _enrich_io(sku, a):
    su = sku.upper()
    if su == 'WBIO-DI-WD-14':
        a.update(io_type='DI', ch=14, di=14, bus='WBIO', pwr='=24 В')
    elif su == 'WBIO-DI-HVD-16':
        a.update(io_type='DI', ch=16, di=16, bus='WBIO')
    elif su == 'WBIO-DI-HVD-8':
        a.update(io_type='DI', ch=8, di=8, bus='WBIO')
    elif su == 'WBIO-DO-R1G-16':
        a.update(io_type='DO', ch=16, do=16, out_t='Реле', bus='WBIO')
    elif su in ('WBIO-DO-R10A-8',):
        a.update(io_type='DO', ch=8, do=8, out_t='Реле', bus='WBIO')
    elif su == 'WBIO-DO-SSR-8':
        a.update(io_type='DO', ch=8, do=8, out_t='Транзистор', bus='WBIO')
    elif su == 'WB-MCM8':
        a.update(io_type='DI', ch=8, di=8, bus='RS-485')
    elif su == 'WB-MAI6':
        a.update(io_type='AI', ch=6, ai=6, bus='RS-485')
    elif su == 'WB-MAO4':
        a.update(io_type='AO', ch=4, ao=4, bus='RS-485')
    elif su.startswith(('WB8', 'WB7')):
        a.update(env='Linux / Node-RED / WB-Rules', bus='Ethernet / RS-485', pwr='=24 В')
    elif su.startswith('WB-MR6'):
        a.update(io_type='DO', ch=6, do=6, out_t='Реле', bus='RS-485')


def items(add):
    if not os.path.exists(_CAT_PATH):
        return 0
    data = json.load(gzip.open(_CAT_PATH, 'rt', encoding='utf-8'))
    n = 0
    for sku, name, price, grp, cat, url in data.get('rows', []):
        ser = re.split(r'[\s\-/]', sku)[0]
        a = {'series': ser, 'group': ser}
        _enrich_io(sku, a)
        st = 'Цена по запросу' if price is None else None
        add(BRAND, cat, sku, name, a, p=price, st=st, u=url or None)
        n += 1
    return n


def plc_wizard_data():
    if not os.path.exists(_PLC_PATH):
        return {}
    return json.load(open(_PLC_PATH, encoding='utf-8'))

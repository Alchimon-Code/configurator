# -*- coding: utf-8 -*-
"""ONI (oni-system.com / IEK Group): ПЛК PLC-430/270, реле PLR, HMI ETG, ПЧ, УПП, двигатели АИР/АИС, датчики."""
import gzip
import json
import os
import re

_BASE = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'oni')
_CAT_PATH = os.path.join(_BASE, 'oni_catalog.json.gz')
_PLC_PATH = os.path.join(_BASE, 'oni_plc_db.json')
BRAND = 'm'

CATS_EXTRA = [
    ('m_plc', 'ONI: ПЛК PLC-430/270, реле PLR и модули расширения'),
    ('m_hmi', 'ONI: панели оператора ETG и промышленные ПК ICW'),
    ('m_drive', 'ONI: преобразователи частоты и устройства плавного пуска'),
    ('m_motor', 'ONI / IEK DRIVE: электродвигатели АИР и АИС'),
    ('m_kip', 'ONI: датчики, приводы заслонок, реле и блоки питания'),
]


def _series_from_sku(sku, cat):
    su = sku.upper()
    if cat == 'm_plc':
        m = re.match(r'(PLC|PLR)-([A-Z0-9]+)', su)
        return f'{m.group(1)}-{m.group(2)}' if m else 'ONI PLC'
    if cat == 'm_hmi':
        return su.split('-')[0]
    if cat == 'm_drive':
        m = re.match(r'(FC-\d+|K750|K751|A650|SFB|SFC|CNT-[A-Z0-9]+)', su)
        return m.group(1) if m else su.split('-')[0]
    if cat == 'm_motor':
        return 'АИС' if su.startswith('AIS') else 'АИР'
    return su.split('-')[0]


def items(add):
    if not os.path.exists(_CAT_PATH):
        return 0
    data = json.load(gzip.open(_CAT_PATH, 'rt', encoding='utf-8'))
    n = 0
    for sku, name, price, sc, cat, url, ex in data.get('rows', []):
        a = {'series': _series_from_sku(sku, cat)}
        if cat == 'm_drive':
            a['group'] = 'УПП' if (sku.upper().startswith(('SFB', 'SFC')) or 'упп ' in name.lower()) else 'ПЧ'
        elif cat == 'm_motor':
            a['group'] = 'Электродвигатели'
        elif cat == 'm_hmi':
            a['group'] = 'Панель оператора' if sku.upper().startswith('ETG') else 'Пром. ПК'
        elif cat == 'm_plc':
            a['group'] = 'ЦПУ' if 'CPU' in sku.upper() else 'Модуль I/O'
        else:
            a['group'] = a['series']
        for k, v in (ex or {}).items():
            a[k] = v
        st = 'Заказная' if sc == 'Z' else None
        if price is None:
            st = st or 'Цена по запросу'
        full_n = name if 'ONI' in name.upper() or 'IEK' in name.upper() else f'{name}, ONI'
        add(BRAND, cat, sku, full_n, a, p=price, st=st, u=url or None)
        n += 1
    return n


def plc_wizard_data():
    if not os.path.exists(_PLC_PATH):
        return {}
    return json.load(open(_PLC_PATH, encoding='utf-8'))

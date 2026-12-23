"""EKF: позиции из мастер-каталога 2026 (№35/1) — таблицы с колонкой «Артикул».

Источник: sources/ekf/ekf_master_items.json (sources/ekf/parse_master_2026.py),
цены и разделы — ekf_price.json (sources/ekf/ekf_price.json, выгрузка прайса сайта).
Позиции из списка пользователя (E.USERS, E.ALT) сюда не попадают: они собраны в data_ekf.py.
Полные характеристики карточек — отдельным словарём (specs()), выводятся в карточке.
"""
import json
import os
import re

import data_ekf as E

_ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources')
_MASTER = os.path.join(_ROOT, 'ekf', 'ekf_master_items.json')
_PRICE = os.path.join(_ROOT, 'ekf', 'ekf_price.json')

# разделы конфигуратора, добавляемые к CATS: (id, название)
CATS_EXTRA = [('e_other', 'Прочая продукция EKF (мастер-каталог)')]

# раздел на сайте (начало заголовка h1 в прайсе) -> раздел конфигуратора
H1 = [
    ('01 ', 'mcb'),
    ('02 ', 'uzo'),
    ('04 ', 'mccb'),
    ('08 ', 'vn'),
    ('06 ', 'km'),
]


def _price():
    try:
        return json.load(open(_PRICE, encoding='utf-8'))
    except Exception:
        return {}


def _cat(sku, name, h1):
    for pref, cat in H1:
        if (h1 or '').startswith(pref):
            if cat == 'uzo' and re.search(r'дифференциальн|АВДТ|дифавтомат', name or '', re.I) \
                    and re.search(r'автомат', name or '', re.I):
                return 'avdt'
            if cat == 'km' and re.match(r'Реле', name or ''):
                return 'relay'
            return cat
    return 'e_other'


def _norm_poles(v):
    m = re.match(r'^(\d)', v)
    return f'{m.group(1)}P' if m else None


def items(add):
    master = json.load(open(_MASTER, encoding='utf-8'))
    price = _price()
    skip = set(E.USERS) | set(E.ALT)
    n = 0
    for x in master:
        sku = x['sku']
        if sku in skip:
            continue
        pr = price.get(sku) or {}
        a = {}
        for k, v in x['params']:
            kl = k.lower()
            if kl.startswith('номинальный ток') and 'cur' not in a:
                m = re.match(r'^\s*(\d+(?:[.,]\d+)?)', v)
                if m:
                    num = float(m.group(1).replace(',', '.'))
                    a['cur'] = int(num) if num.is_integer() else num
            elif kl.startswith('количество полюсов') and 'poles' not in a:
                p = _norm_poles(v)
                if p:
                    a['poles'] = p
            elif kl.startswith('характеристик') and 'curve' not in a and len(v) <= 3:
                a['curve'] = v
        name = (x.get('name') or pr.get('name') or '').strip()
        rrc = pr.get('rrc')
        st = pr.get('status')
        add('e', _cat(sku, name, pr.get('h1')), sku, E_brand(name), a,
            p=rrc if rrc else None, st=st if st and st != 'Регулярная' else None,
            u=pr.get('link') or None, d=name)
        n += 1
    return n


def E_brand(name):
    return name if 'EKF' in name.upper() else f'{name} EKF'


def specs():
    """Характеристики карточек EKF: словари keys/vals и cards[артикул] = [ключ, значение, ...]."""
    master = json.load(open(_MASTER, encoding='utf-8'))
    keys, kidx, vals, vidx, cards = [], {}, [], {}, {}

    def ki(k):
        if k not in kidx:
            kidx[k] = len(keys)
            keys.append(k)
        return kidx[k]

    def vi(v):
        if v not in vidx:
            vidx[v] = len(vals)
            vals.append(v)
        return vidx[v]

    for x in master:
        flat = []
        for k, v in x['params']:
            flat += [ki(k), vi(v)]
        if flat:
            cards[x['sku']] = flat
    return dict(keys=keys, vals=vals, cards=cards)

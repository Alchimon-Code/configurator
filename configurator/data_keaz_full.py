"""КЭАЗ: полный каталог keaz.ru (49 625 карточек из sitemap, выгрузка 22.12.2026).

Источник: sources/keaz/keaz_full.json (сжато скриптом sources/keaz/compact.py).
Позиции из списка пользователя (K.USERS) и их аксессуары сюда не попадают:
они уже собраны в data_keaz.py с проверенными профилями и совместимостью.
"""
import json
import os

import data_keaz as K

_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'keaz', 'keaz_full.json')
URL = 'https://keaz.ru/catalog/product/'

# верхний раздел на сайте -> раздел конфигуратора
TOP = {
    'Силовые автоматические выключатели': 'k_power',
    'Устройства на DIN-рейку': 'k_din',
    'Выключатели-разъединители, разъединители, переключатели и предохранители': 'k_switch',
    'Пускорегулирующая аппаратура': 'k_ctrl',
    'Реле': 'k_auto',
    'Автоматизация': 'k_auto',
    'Оборудование высоковольтное до 35кВ': 'k_hv',
}

# разделы конфигуратора, добавляемые к CATS: (id, название). Короткие подписи кнопок — в template.html (CATSHORT)
CATS_EXTRA = [
    ('k_power', 'Силовые автоматические выключатели КЭАЗ'),
    ('k_din', 'Устройства на DIN-рейку КЭАЗ'),
    ('k_switch', 'Выключатели-разъединители и предохранители КЭАЗ'),
    ('k_ctrl', 'Пускорегулирующая аппаратура КЭАЗ'),
    ('k_auto', 'Реле и автоматизация КЭАЗ'),
    ('k_hv', 'Высоковольтное оборудование до 35 кВ КЭАЗ'),
    ('k_other', 'Прочая продукция КЭАЗ'),
    ('k_nosec', 'КЭАЗ: позиции без раздела на сайте'),
]

# параметры фильтров по разделам (порядок = приоритет)
PARAMS_EXTRA = {
    'k_power': ['cur', 'poles', 'icu'],
    'k_din': ['poles', 'curve', 'cur', 'leak', 'type', 'icu'],
    'k_switch': ['cur', 'poles'],
    'k_ctrl': ['cur', 'poles'],
    'k_hv': ['cur'],
    'k_nosec': ['cur', 'poles', 'icu'],
}


def section(cat_path):
    top = cat_path.split(' / ')[0] if cat_path else ''
    return TOP.get(top, 'k_other') if top else 'k_nosec'


_SPECS = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'keaz', 'keaz_specs.json')


def specs():
    """Все характеристики карточек КЭАЗ: словари keys/vals и cards[артикул] = [ключ, значение, ...]."""
    return json.load(open(_SPECS, encoding='utf-8'))


def load():
    d = json.load(open(_PATH, encoding='utf-8'))
    return d['cats'], d['items']


def items(out_items, add):
    """add(b, c, s, n, a, **kw) — функция из build.py."""
    cats, recs = load()
    skip = set(K.USERS)
    n = 0
    for r in recs:
        s = str(r['s'])
        if s in skip:
            continue
        cat_path = cats[r['c']]
        add('k', section(cat_path), s, r['n'], dict(r.get('a') or {}), u=URL + s)
        n += 1
    return n

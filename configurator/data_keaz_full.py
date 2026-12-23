"""КЭАЗ: полный каталог keaz.ru (49 625 карточек из sitemap, выгрузка 22.12.2026).

Источник: sources/keaz/keaz_full.json (сжато скриптом sources/keaz/compact.py).
Позиции из списка пользователя (K.USERS) и их аксессуары сюда не попадают:
они уже собраны в data_keaz.py с проверенными профилями и совместимостью.
"""
import json
import os
import re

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


# карточки без раздела на сайте: раздел по началу названия (порядок важен, первое совпадение побеждает)
BY_NAME = [
    (r'^Выключатель автоматический.*(модульн|OptiDin|\bBM\d|\bBM\b|\bVD\d)', 'k_din'),
    (r'^Выключатель автоматический', 'k_power'),
    (r'^Выключатель нагрузки', 'k_switch'),
    (r'^(Выключатель-разъединитель|Разъединитель|Переключатель|Предохранитель)', 'k_switch'),
    (r'^(Выключатель вакуумный|Разъединитель высоковольтный|Изолятор высоковольтный)', 'k_hv'),
    (r'^(Контактор|Мини-контактор|Пускатель|Катушка|Реле перегрузки|Сборка контакторов|Дроссель|'
     r'Преобразователь частоты|Устройство плавного)', 'k_ctrl'),
    (r'^Реле', 'k_auto'),
    (r'^(Трансформатор|Измерительный трансформатор)', 'k_other'),
]


def section(cat_path, name=''):
    top = cat_path.split(' / ')[0] if cat_path else ''
    if top:
        return TOP.get(top, 'k_other')
    for pat, sec in BY_NAME:
        if re.search(pat, name or ''):
            return sec
    return 'k_nosec'


_SPECS = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'keaz', 'keaz_specs.json')


def specs():
    """Все характеристики карточек КЭАЗ: словари keys/vals и cards[артикул] = [ключ, значение, ...]."""
    return json.load(open(_SPECS, encoding='utf-8'))


def load():
    d = json.load(open(_PATH, encoding='utf-8'))
    return d['cats'], d['items']


_PRICES = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'keaz', 'keaz_prices.json')


def prices():
    """Цены и статусы карточек КЭАЗ: id -> [базовая цена, цена по запросу, снят, id замены]."""
    return json.load(open(_PRICES, encoding='utf-8'))


_LAT = str.maketrans('АВЕКМНОРСТХаве', 'ABEKMHOPCTXabe')


_NOUSE = re.compile(r'^не использовать\s+', re.I)


def dif_name(name):
    """Название без служебной пометки сайта «не использовать»."""
    return _NOUSE.sub('', (name or '').strip())


def dif_cat(name):
    """Дифзащита КЭАЗ → общие разделы конфигуратора.
    АВДТ и АВДТ с дуговой защитой (AFDD) → avdt; ВДТ без защиты от сверхтоков (УЗО) и моторприводы с ВДТ → uzo."""
    n = dif_name(name)
    if re.match(r'^(АВДТ|Устройство защиты от дугового пробоя с АВДТ)', n):
        return 'avdt'
    if re.match(r'^(ВДТ|Моторпривод .*\+ ВДТ)', n):
        return 'uzo'
    return None


def dif_params(cat, name, a):
    """Параметры дифзащиты из названия (кривая, тип) и из характеристик карточки (ток, полюса, утечка)."""
    n = (name or '').strip()
    m = re.search(r'\b([BCDK])(\d+)\b', n)
    curve = m.group(1) if (m and cat == 'avdt') else None
    t = re.search(r'-(АС|AC|А|A)-', n)
    typ = (t.group(1).translate(_LAT) if t else None)
    if cat == 'avdt':
        series = 'OptiDin VD63 (КЭАЗ)' if 'VD63' in n else ('AFDD (КЭАЗ)' if 'AFDD' in n else 'АВДТ (КЭАЗ)')
    else:
        series = 'ВД1-63 (КЭАЗ)' if 'ВД1' in n else 'ВДТ (КЭАЗ)'
    p = {'series': series, 'poles': f"{a['poles']}P" if a.get('poles') else None,
         'cur': a.get('cur'), 'leak': a.get('leak'), 'type': typ, 'icu': a.get('icu')}
    if cat == 'avdt':
        p['curve'] = curve
    return {k: v for k, v in p.items() if v is not None}


def items(out_items, add):
    """add(b, c, s, n, a, **kw) — функция из build.py."""
    cats, recs = load()
    PR = prices()
    skip = set(K.USERS)
    n = 0
    for r in recs:
        s = str(r['s'])
        if s in skip:
            continue
        cat_path = cats[r['c']]
        base, close, deleted, repl = PR.get(s, [None, 0, 0, None])
        st = 'Снят с сайта' if deleted else ('Цена по запросу' if (close or base is None) else None)
        fl = [['info', f'На сайте заменён на артикул {repl}.']] if repl else []
        name = dif_name(r['n'])
        if name != (r['n'] or '').strip():
            fl.append(['warn', 'На сайте помечено «не использовать» (новых проектов не рекомендуется).'])
        a = dict(r.get('a') or {})
        dc = dif_cat(r['n'])
        if dc:
            a = dif_params(dc, name, a)
            c = dc
        else:
            c = section(cat_path, name)
        add('k', c, s, name, a, u=URL + s,
            p=None if (deleted or close) else base, st=st, f=fl or None)
        n += 1
    return n

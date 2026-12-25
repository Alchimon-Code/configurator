"""EKF: позиции из мастер-каталога 2026 (№35/1) — таблицы с колонкой «Артикул».

Источник: sources/ekf/ekf_master_items.json (sources/ekf/parse_master_2026.py),
цены и разделы — ekf_price.json (sources/ekf/ekf_price.json, выгрузка прайса сайта).
Позиции из списка пользователя (E.USERS, E.ALT) сюда не попадают: они собраны в data_ekf.py.
Полные характеристики карточек — отдельным словарём (specs()), выводятся в карточке.
"""
import gzip
import json
import os
import re
import urllib.parse

import data_ekf as E

_ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources')
_MASTER = os.path.join(_ROOT, 'ekf', 'ekf_master_items.json')
_PRICE = os.path.join(_ROOT, 'ekf', 'ekf_price.json')
_URLS_GZ = os.path.join(_ROOT, 'ekf', 'ekf_urls.json.gz')
_EKF_SEARCH = 'https://ekfgroup.com/ru/search?q='


def _direct_urls():
    if not os.path.exists(_URLS_GZ):
        return {}
    try:
        d = json.load(gzip.open(_URLS_GZ, 'rt', encoding='utf-8'))
        pref = d.get('prefix') or 'https://ekfgroup.com/ru/catalog/products/'
        return {k: (v if str(v).startswith('http') else pref + v) for k, v in (d.get('urls') or {}).items()}
    except Exception:
        return {}


def _ekf_url(sku, pr, direct):
    u = pr.get('link') or direct.get(sku)
    if u:
        return u
    return _EKF_SEARCH + urllib.parse.quote(sku, safe='-_.')
# карточки сайта EKF (выгрузка crawl_ekf_site.py): копия в репозитории, либо рабочая папка выгрузки
_SITE_CANDIDATES = [os.path.join(_ROOT, 'ekf', 'site', 'catalog_specs.jsonl'),
                    '/home/user/sources/ekf/site/catalog_all.jsonl']
_SITE = next((p for p in _SITE_CANDIDATES if os.path.exists(p)), _SITE_CANDIDATES[0])

# разделы конфигуратора, добавляемые к CATS: (id, название)
CATS_EXTRA = [
    ('e_other', 'Прочая продукция EKF (мастер-каталог)'),
    ('e_ctl', 'EKF: кнопки, автоматизация и сигнальная арматура'),
]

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


# разделы сайта EKF (начало заголовка h1 в прайсе) -> раздел конфигуратора; для позиций, которых нет в мастер-каталоге
H1_PRICE = {
    '01': 'mcb', '02': 'uzo', '03': 'surge', '04': 'mccb', '05': 'acb', '06': 'km', '08': 'vn',
    '07': 'e_ctl', '09': 'e_ctl', '25': 'e_ctl', '32': 'e_ctl', '33': 'e_ctl', '37': 'e_ctl',
    '10': 'enc', '11': 'enc', '12': 'enc', '13': 'enc', '14': 'enc', '16': 'enc',
    '17': 'i_elec', '22': 'acc', '23': 'acc', '24': 'i_elec',
    '19': 'meas', '20': 'meas', '21': 'meas',
    '26': 'i_mount', '27': 'i_mount', '28': 'i_mount', '30': 'i_mount', '31': 'i_mount',
    '34': 'psu', '35': 'i_light', '36': 'i_tele', '38': 'i_tele',
}
_POLES = re.compile(r'\b([1-4])P(?:\+N)?\b')
_CURR = re.compile(r'\b(\d+(?:[.,]\d+)?)\s?A\b')
_CURVE = re.compile(r'\((B|C|D|K|Z)\)')
_ICU = re.compile(r'\b(\d+(?:[.,]\d+)?)\s?kA\b')


def _price_cat(name, h1):
    code = (h1 or '')[:2]
    cat = H1_PRICE.get(code, 'e_other')
    if cat == 'uzo' and re.search(r'дифференциальн|АВДТ|дифавтомат', name or '', re.I) and re.search(r'автомат', name or '', re.I):
        return 'avdt'
    if cat == 'km' and re.match(r'Реле', name or ''):
        return 'relay'
    return cat


def _price_attrs(name, cat):
    """Параметры из названия (полюса, ток, кривая, отключающая способность) для позиций без карточки."""
    a = {}
    m = _POLES.search(name)
    if m:
        a['poles'] = f'{m.group(1)}P'
    m = _CURR.search(name)
    if m:
        v = float(m.group(1).replace(',', '.'))
        a['cur'] = int(v) if v.is_integer() else v
    m = _CURVE.search(name)
    if m and cat in ('mcb', 'avdt', 'mccb'):
        a['curve'] = m.group(1)
    m = _ICU.search(name)
    if m and cat in ('mcb', 'avdt', 'mccb', 'acb'):
        a['icu'] = m.group(1).replace('.', ',') + ' кА'
    if cat == 'relay':
        from route import _from_name
        a = _from_name(name, a)
    return a


def _site_specs():
    """Характеристики карточек сайта EKF: sku -> список [название, значение] (выгрузка crawl_ekf_site.py)."""
    out = {}
    if not os.path.exists(_SITE):
        return out
    for line in open(_SITE, encoding='utf-8'):
        try:
            r = json.loads(line)
        except Exception:
            continue
        sku = str(r.get('sku') or '').strip()
        if sku and r.get('specs') and sku not in out:
            out[sku] = r['specs']
    return out


def _site_attrs(specs):
    """Параметры фильтров из характеристик сайта: полюса, ток, кривая, размеры (мм)."""
    a = {}
    d = {k: v for k, v in specs if k}
    p = d.get('Общее количество полюсов')
    if p and re.match(r'^\d', str(p)):
        a['poles'] = f"{re.match(r'^(\d)', str(p)).group(1)}P"
    c = d.get('Номинальный ток, А')
    if c:
        m = re.match(r'^\s*(\d+(?:[.,]\d+)?)', str(c))
        if m:
            v = float(m.group(1).replace(',', '.'))
            a['cur'] = int(v) if v.is_integer() else v
    cu = d.get('Характеристика срабатывания (кривая тока)')
    if cu and len(str(cu)) <= 3:
        a['curve'] = str(cu).strip()
    for key, lab in (('Ширина, мм', 'w'), ('Высота, мм', 'h'), ('Глубина, мм', 'd')):
        v = d.get(key)
        if v and re.match(r'^\s*\d', str(v)):
            num = int(round(float(re.match(r'^\s*(\d+(?:[.,]\d+)?)', str(v)).group(1).replace(',', '.'))))
            if num > 0:
                a[lab] = str(num)
    return a


def _norm_poles(v):
    m = re.match(r'^(\d)', v)
    return f'{m.group(1)}P' if m else None


def items(add):
    master = json.load(open(_MASTER, encoding='utf-8'))
    price = _price()
    direct = _direct_urls()
    skip = set(E.USERS) | set(E.ALT) | {'acb-45-uvr-3200-6300-230ac'}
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
            u=_ekf_url(sku, pr, direct), d=name)
        n += 1
    # позиции прайса сайта, которых нет в мастер-каталоге: раздел по h1, цена РРЦ, параметры из названия
    master_ids = {x['sku'] for x in master}
    site_sp = _site_specs()
    for sku, pr in price.items():
        if sku in master_ids or sku in skip:
            continue
        name = (pr.get('name') or '').strip()
        if not name:
            continue
        cat = _price_cat(name, pr.get('h1'))
        rrc = pr.get('rrc')
        st = pr.get('status')
        st = st if st and st != 'Регулярная' else None
        if not rrc and not st:
            st = 'Цена по запросу'
        attrs = _price_attrs(name, cat)
        if sku in site_sp:
            attrs.update(_site_attrs(site_sp[sku]))
        add('e', cat, sku, E_brand(name), attrs,
            p=rrc if rrc else None, st=st, u=_ekf_url(sku, pr, direct), d=name)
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
    msku = {x['sku'] for x in master}
    for sku, specs_ in _site_specs().items():
        if sku in msku:
            continue
        flat = []
        for k, v in specs_:
            flat += [ki(k), vi(v)]
        if flat:
            cards[sku] = flat
    return dict(keys=keys, vals=vals, cards=cards)

"""IEK (iek.ru): каталог товаров — модульное оборудование, коммутация, автоматика, монтаж, кабельная продукция и прочее.

Источник: sources/brands/iek/cards.jsonl (выгрузка crawl_iek.py из sources/brands/iek/urls.txt).
Публичных цен на сайте IEK нет: все позиции — «Цена по запросу». Размеры переводятся в миллиметры.
"""
import json
import os
import re

_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'iek', 'cards.jsonl')
URL_BASE = 'https://www.iek.ru'

# верхний раздел на сайте → раздел конфигуратора
SECTION = {
    'modulnoe_oborudovanie': 'i_modul',
    'oborudovanie_kommutatsionnoe_i_ustroystva_upravleniya': 'i_switch',
    'avtomatizatsiya_zdaniy_i_protsessov': 'i_auto',
    'izdeliya_elektromontazhnye_i_instrumenty': 'i_mount',
    'izdeliya_elektroustanovochnye_udliniteli_i_silovye_razemy': 'i_elec',
    'asip_kabelnye_mufty_silovye_nakonechniki_i_gilzy': 'i_cable',
    'metallokonstruktsii_dlya_naruzhnogo_osveshcheniya': 'i_light',
    'oborudovanie_telekommunikatsionnoe': 'i_tele',
    'elementy_pitaniya': 'i_other',
    'limitirovannyy_assortiment_legrand': 'i_other',
}

CATS_EXTRA = [
    ('i_modul', 'IEK: модульное оборудование'),
    ('i_switch', 'IEK: коммутационное оборудование и управление'),
    ('i_auto', 'IEK: автоматизация зданий и процессов'),
    ('i_mount', 'IEK: электромонтажные изделия и инструменты'),
    ('i_elec', 'IEK: электроустановочные изделия, удлинители, разъёмы'),
    ('i_cable', 'IEK: кабельные муфты, наконечники, гильзы'),
    ('i_light', 'IEK: металлоконструкции для наружного освещения'),
    ('i_tele', 'IEK: телекоммуникационное оборудование'),
    ('i_other', 'IEK: прочее'),
]

PARAMS_EXTRA = {c: ['h', 'w', 'd'] for c, _ in CATS_EXTRA}

_MM = {'h': ['Высота, мм', 'Высота'], 'w': ['Ширина, мм', 'Ширина'], 'd': ['Глубина, мм', 'Глубина']}
_CM = {'h': 'Высота, см', 'w': 'Ширина, см', 'd': 'Глубина, см'}


def _num(s):
    m = re.search(r'\d+(?:[.,]\d+)?', s or '')
    return float(m.group(0).replace(',', '.')) if m else None


def _dims(opts):
    """Габариты в мм: из полей «мм» либо из полей «см» (×10)."""
    out = {}
    for k in ('h', 'w', 'd'):
        v = None
        for key in _MM[k]:
            if opts.get(key):
                v = _num(opts[key])
                break
        if v is None and opts.get(_CM[k]):
            c = _num(opts[_CM[k]])
            v = c * 10 if c is not None else None
        if v is not None and v > 0:
            out[k] = str(int(round(v)))
    return out


def items(add):
    """add(b, c, s, n, a, **kw) — функция из build.py. Возвращает число добавленных позиций."""
    if not os.path.exists(_PATH):
        return 0
    n = 0
    seen = set()
    for line in open(_PATH, encoding='utf-8'):
        try:
            card = json.loads(line)
        except Exception:
            continue
        art = (card.get('article') or '').strip()
        name = (card.get('name') or '').strip()
        if not art or not name:
            continue
        parts = card['url'].split('/products/catalog/', 1)[-1].split('/')
        cat = SECTION.get(parts[0], 'i_other')
        s = art[:120]
        if s in seen:
            continue
        seen.add(s)
        opts = card.get('options') or {}
        a = _dims(opts)
        ip = opts.get('Степень защиты IP') or opts.get('Степень защиты')
        if ip:
            a['ip'] = ip if ip.upper().startswith('IP') else f'IP{ip}'
        add('i', cat, s, name, a, u=card['url'], p=None, st='Цена по запросу',
            f=[['info', 'Публичной цены на сайте IEK нет: уточняйте у производителя.']])
        n += 1
    return n

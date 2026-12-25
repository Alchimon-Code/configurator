"""IEK (iek.ru): полный официальный каталог из прайс-листа IEK Group (с НДС) и карточек cards.jsonl.

Источники:
- sources/brands/iek/iek_catalog.json.gz (fetch_iek_price.py, официальный прайс iek.ru/products/price/)
- fallback: sources/brands/iek/cards.jsonl (crawl_iek.py)
Ссылки ведут напрямую на карточки iek.ru (где есть в cards.jsonl) либо на официальный QR-редирект https://qr.iek.group/<SKU>.
"""
import gzip
import json
import os
import re
import urllib.parse

_DIR = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'iek')
_GZ = os.path.join(_DIR, 'iek_catalog.json.gz')
_PATH = os.path.join(_DIR, 'cards.jsonl')
URL_BASE = 'https://www.iek.ru'
QR_BASE = 'https://qr.iek.group/'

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
    ('i_mount', 'Электромонтажные изделия, клеммы и кабель-каналы'),
    ('i_elec', 'Электроустановочные изделия, розетки и удлинители'),
    ('i_cable', 'IEK: кабельные муфты, наконечники, гильзы'),
    ('i_light', 'Освещение, светильники и опоры'),
    ('i_tele', 'Телекоммуникационное и IT-оборудование'),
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
    if os.path.exists(_GZ):
        data = json.load(gzip.open(_GZ, 'rt', encoding='utf-8'))
        rows = data.get('items') or []
        n = 0
        for rec in rows:
            s = rec['s']
            u = rec.get('u') or (QR_BASE + urllib.parse.quote(s, safe='-_.'))
            p = rec.get('p')
            st = rec.get('st')
            add('i', rec['c'], s, rec['n'], rec.get('a') or {}, u=u, p=p, st=st)
            n += 1
        return n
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
        ip = opts.get('Степень защиты - IP') or opts.get('Степень защиты IP') or opts.get('Степень защиты')
        if ip:
            mip = re.search(r'IP\s*(\d{2})', str(ip), re.I)
            if mip:
                a['ip'] = 'IP' + mip.group(1)
            elif re.fullmatch(r'\d{2}', str(ip).strip()):
                a['ip'] = 'IP' + str(ip).strip()
        mat = opts.get('Материал корпуса') or opts.get('Материал')
        if mat and len(str(mat).strip()) <= 40:
            a['material'] = str(mat).strip()
        col = opts.get('Цвет')
        if col and len(str(col).strip()) <= 35:
            a['color'] = str(col).strip()
        cur_s = opts.get('Номин ток, А') or opts.get('Номинальный ток, А')
        if cur_s:
            cn = _num(str(cur_s))
            if cn is not None and 0 < cn <= 6300:
                a['cur'] = int(cn) if cn.is_integer() else cn
        pol_s = opts.get('Количество полюсов') or opts.get('Общее количество полюсов')
        if pol_s:
            mp = re.match(r'^([1-4])\b', str(pol_s).strip())
            if mp:
                a['poles'] = f'{mp.group(1)}P'
        crv = opts.get('Характеристика срабатывания - кривая тока')
        if crv and str(crv).strip() in ('B', 'C', 'D', 'K', 'Z'):
            a['curve'] = str(crv).strip()
        add('i', cat, s, name, a, u=card['url'], p=None, st='Цена по запросу')
        n += 1
    return n

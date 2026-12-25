"""Systeme Electric (systeme.ru) и Dekraft (dek.ru): карточки товаров с официальных сайтов.

Источники: sources/brands/systeme/products.jsonl и sources/brands/dekraft/products.jsonl
(выгрузка fetch_products.py: JSON-LD + характеристики из __NUXT__).
Цена: публикуется на сайте (JSON-LD offers.price) — показывается с пометкой источника.
Нет цены на сайте — «Цена по запросу».
Разделы: по ключевым словам в названии (на сайте категории товара в карточке не выводятся).
Габариты: в карточках сайта не выводятся, поэтому не заполняются.
"""
import json
import os
import re

_BASE = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands')
SOURCES = {
    's': (os.path.join(_BASE, 'systeme', 'products.jsonl'), 'systeme.ru', 'Systeme Electric'),
    'd': (os.path.join(_BASE, 'dekraft', 'products.jsonl'), 'dek.ru', 'Dekraft'),
}

# (ключевые слова в названии, раздел) — порядок важен: первое совпадение
RULES = [
    (r'узо|дифференциальн|дифавтомат|блок дифференциального|дифф', 'sd_uzo'),
    (r'автоматический выключатель|автомат|авт\.? ?выкл|systemepact|\bspc\b|\bccb\b|\bАВ\b|\bАВ\s?\d|выключатель нагрузки|выключатель-разъединитель|разъединитель|рубильник|рукоятк|выкат|вакуум|acb|mccb|mcb|расцепител|ударн|удлинительн|полюс', 'sd_break'),
    (r'плавного пуска|сигнальн|лампа|извещател|контактор|пускател|реле|тепловое|защита двигател|mfr|mrd|контактный блок|блок-контакт|контактн', 'sd_ctrl'),
    (r'розетк|выключател|переключател|рамк|механизм|вывод кабеля|usb|\btv\b|интернет|rj-?45|rj-?11|коннектор|glossa|atlasdesign|artgallery|blanca|infinity|этюд', 'sd_socket'),
    (r'шкаф|щит|бокс|корпус|кожух', 'sd_cab'),
    (r'ибп|ups|преобразовател|частот|контроллер|модуль|датчик|привод|клапан|мотор|термостат|сенсор|аккумулятор|акб|упп|радиатор|лицензи|\bПО\b|platform|se-p|обн|трансформатор тока|\bТТ\b|нагревательн|теплый пол|теплые пол', 'sd_auto'),
    (r'кабель-канал|короб|гофр|кабельн|лоток|разделитель|стяжк|изолент|скоб|хомут|multitrack|шина|трек', 'sd_mount'),
]
CATS_EXTRA = [
    ('sd_break', 'Систем/Декрафт: автоматические выключатели и разъединители'),
    ('sd_uzo', 'Систем/Декрафт: УЗО и дифавтоматы'),
    ('sd_ctrl', 'Систем/Декрафт: контакторы, реле и пускатели'),
    ('sd_socket', 'Систем/Декрафт: розетки, выключатели и разъёмы'),
    ('sd_cab', 'Систем/Декрафт: шкафы, щиты и корпуса'),
    ('sd_auto', 'Систем/Декрафт: автоматика, ИБП и приводы'),
    ('sd_mount', 'Систем/Декрафт: кабельные каналы и монтаж'),
    ('sd_other', 'Систем/Декрафт: прочее'),
]
PARAMS_EXTRA = {c: [] for c, _ in CATS_EXTRA}
_RX = [(re.compile(p, re.I), c) for p, c in RULES]


def _section(name):
    for rx, c in _RX:
        if rx.search(name or ''):
            return c
    return 'sd_other'


def _price(v):
    if v is None:
        return None
    s = re.sub(r'[^\d.,]', '', str(v)).replace(',', '.')
    try:
        val = int(round(float(s)))
        return val if val > 0 else None
    except ValueError:
        return None


_SER_RE = re.compile(
    r'\b(Systeme9|City9|SystemePact|EasyPact|Glossa|AtlasDesign|ArtGallery|Blanca|Infinity|Этюд|'
    r'DekraftUno|ВА-\d{3}|ДИФ-\d{3}|УЗО-\d{2,3}|ВДТ-\d{2,3}|КМ-\d{3}|ВН-\d{3}|ВР-\d{3})\b', re.I)
_POLES_RE = re.compile(r'\b([1-4])\s*[PР](\+N)?\b', re.I)
_CUR_RE = re.compile(r'(?<![кmkMм\d.,])(\d+(?:[.,]\d+)?)\s*[АA](?![а-яa-z])', re.I)
_CURVE_RE = re.compile(r'(?:\b([BCDKZ])\s*\d{1,3}\s*[АA]?\b|\b\d{1,3}\s*[АA]\s+([BCDKZ])\b)')
_ICU_RE = re.compile(r'\b(\d+(?:[.,]\d+)?)\s*(?:кА|kA)\b', re.I)
_LEAK_RE = re.compile(r'\b(10|30|100|300|500)\s*(?:мА|mA)\b', re.I)
_IP_RE = re.compile(r'\bIP\s*(\d{2})\b', re.I)
_RAL_RE = re.compile(r'\bRAL\s*(\d{4})\b', re.I)
_HWD_RE = re.compile(r'ВхШ(?:хГ)?\s*[:=]?\s*(\d{2,4})\s*[хx×]\s*(\d{2,4})(?:\s*[хx×]\s*(\d{2,4}))?', re.I)


def _dedup_words(s):
    parts = s.split()
    if len(parts) >= 2 and len(parts) % 2 == 0 and parts[:len(parts) // 2] == parts[len(parts) // 2:]:
        return ' '.join(parts[:len(parts) // 2])
    return s


def _extract_attrs(r, brand, cat, name, label):
    a = {}
    # характеристики со страницы systeme.ru
    for kv in (r.get('characteristics') or []):
        if not isinstance(kv, list) or len(kv) != 2:
            continue
        k, v = str(kv[0]).strip().lower(), str(kv[1]).strip()
        if not v:
            continue
        if k == 'серия' and 'series' not in a:
            s = _dedup_words(v)
            if len(s) <= 40:
                a['series'] = f'{s} ({label})'
        elif k.startswith('степень защиты ip') and 'ip' not in a:
            m = _IP_RE.search(v)
            if m:
                a['ip'] = 'IP' + m.group(1)
        elif k in ('цветовой оттенок', 'цвет') and 'color' not in a and len(v) <= 35:
            a['color'] = v
        elif k == 'материал' and 'material' not in a and len(v) <= 40:
            a['material'] = v
        elif k == 'номинальный ток' and 'cur' not in a:
            m = _CUR_RE.search(v)
            if m:
                fv = float(m.group(1).replace(',', '.'))
                if 0 < fv <= 6300:
                    a['cur'] = int(fv) if fv.is_integer() else fv

    if 'series' not in a:
        m = _SER_RE.search(name)
        if m:
            a['series'] = f'{m.group(1)} ({label})'
    if 'poles' not in a:
        m = _POLES_RE.search(name)
        if m:
            a['poles'] = f'{m.group(1)}P' + ('+N' if m.group(2) else '')
    if 'cur' not in a:
        m = _CUR_RE.search(name)
        if m:
            fv = float(m.group(1).replace(',', '.'))
            if 0 < fv <= 6300:
                a['cur'] = int(fv) if fv.is_integer() else fv
    if 'curve' not in a and cat in ('sd_break', 'sd_uzo', 'mcb', 'avdt'):
        m = _CURVE_RE.search(name)
        if m:
            a['curve'] = m.group(1) or m.group(2)
    if 'icu' not in a:
        m = _ICU_RE.search(name)
        if m:
            a['icu'] = m.group(1).replace('.', ',') + ' кА'
    if 'leak' not in a:
        m = _LEAK_RE.search(name)
        if m:
            a['leak'] = int(m.group(1))
    if 'ip' not in a:
        m = _IP_RE.search(name)
        if m:
            a['ip'] = 'IP' + m.group(1)
    if 'color' not in a:
        m = _RAL_RE.search(name)
        if m:
            a['color'] = 'RAL' + m.group(1)
    if cat in ('sd_cab', 'enc', 'sd_other'):
        m = _HWD_RE.search(name)
        if m:
            a['h'] = m.group(1)
            a['w'] = m.group(2)
            if m.group(3):
                a['d'] = m.group(3)
    return a


def items(add):
    """add(b, c, s, n, a, **kw) — функция из build.py. Возвращает число добавленных позиций."""
    n = 0
    for brand, (path, site, label) in SOURCES.items():
        if not os.path.exists(path):
            continue
        seen = set()
        for line in open(path, encoding='utf-8'):
            try:
                r = json.loads(line)
            except Exception:
                continue
            # dek.ru: артикул — код в адресе /tovar/<артикул> (поле sku у вариантов исполнения общее для модели)
            art = (r.get('sku') or '').strip()
            if brand == 'd' and r.get('src'):
                art = r['src'].rstrip('/').rsplit('/', 1)[-1]
            name = (r.get('name') or '').strip()
            if not art or not name or art in seen:
                continue
            seen.add(art)
            cat = _section(name)
            price = _price(r.get('price'))
            kw = dict(u=r.get('url') or r.get('src'), p=price,
                      st=None if price is not None else 'Цена по запросу', f=None)
            add(brand, cat, art, name, _extract_attrs(r, brand, cat, name, label), **kw)
            n += 1
    return n

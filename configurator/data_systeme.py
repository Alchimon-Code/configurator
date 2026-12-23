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
        return int(round(float(s)))
    except ValueError:
        return None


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
            flags = []
            if r.get('etim'):
                flags = []
            kw = dict(u=r.get('url') or r.get('src'), p=price,
                      st=None if price is not None else 'Цена по запросу', f=flags or None)
            add(brand, cat, art, name, {'group': label}, **kw)
            n += 1
    return n

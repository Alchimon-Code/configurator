"""Provento (Провенто): вся номенклатура по прайс-листу provento-electro.ru (/upload/price.xlsx, цена с 01.12.2026, с НДС).

Источник: sources/brands/provento_el/price_items.json (разбор price_parse.py).
Разделы прайса: 3–7 — корпуса и шкафы; 1–2 — клеммы, реле, ИБП, микроклимат; 8–10 — крепёж, принадлежности, фурнитура.
Габариты (высота, ширина, глубина) для серий M и S берутся из кода корпуса по техническому каталогу (catalog_codes.json):
код 800×1000×250 мм — это MED 80.100.25. Для 19-дюймовых серий размеры — по странице каталога.
Позиции, выведенные из ассортимента, показываются с предупреждением и артикулом замены из прайса.
"""
import json
import re
import os

_HERE = os.path.dirname(os.path.abspath(__file__))
_PRICE = os.path.join(_HERE, '..', 'sources', 'brands', 'provento_el', 'price_items.json')
_CODES = os.path.join(_HERE, '..', 'sources', 'brands', 'provento_el', 'catalog_codes.json')
PRICE_URL = 'https://www.provento-electro.ru/upload/price.xlsx'
CATALOG_PDF = 'https://www.ros-electric.ru/upload/provento%20ros-electric.ru.pdf'

CATS_EXTRA = [
    ('p_cab', 'Шкафы и корпуса Провенто'),
    ('p_el', 'Клеммы, реле, ИБП и микроклимат Провенто'),
    ('p_acc', 'Принадлежности и фурнитура Провенто'),
]

PARAMS_EXTRA = {
    'p_cab': ['h', 'w', 'd'],
    'p_el': ['group'],
    'p_acc': ['group'],
}

_SECTION_CAT = {
    '1': 'p_el', '2': 'p_el',
    '3': 'p_cab', '4': 'p_cab', '5': 'p_cab', '6': 'p_cab', '7': 'p_cab',
    '8': 'p_acc', '9': 'p_acc', '10': 'p_acc',
}
_SECTION_NAME = {'p_cab': 'Корпуса и шкафы', 'p_el': 'Клеммы, реле, ИБП, микроклимат', 'p_acc': 'Принадлежности и фурнитура'}


def _num(v):
    try:
        return int(v)
    except (TypeError, ValueError):
        return None


# ---- совместимость шкафов MF (серия MPx) с комплектующими ----
# Правило из технического каталога 2026 (состав комплектаций, напр. AMFP 200.80.40):
# в коде размеры в десятках мм: H.W.D, например MF 200.80.40 = высота 2000, ширина 800, глубина 400 мм.
# Дверь D H.W, задняя панель BP H.W, монтажная панель MP H.W — по высоте и ширине;
# боковая панель SP H.D — по высоте и глубине; цоколь: передние/задние ZA W.00 — по ширине, боковые ZA 00.D — по глубине.
# Телекоммуникационные (IT, IPx) и цветные (RAL) исполнения в подборе не участвуют.
_COMPAT_ROLES = [
    # (роль, признак по названию, регэксп кода, правило)
    ('Дверь', 'Дверь для шкафа MPx', r'^D (\d{3})\.(\d{2,3})( D)?$', 'HW'),
    ('Панель задняя', 'Панель задняя', r'^BP (\d{3})\.(\d{2,3})$', 'HW'),
    ('Панель задняя из нержавеющей стали', 'Панель задняя из нержавеющей стали', r'^BP (\d{3})\.(\d{2,3})(?: S)?$', 'HW'),
    ('Монтажная панель', 'Панель монтажная для шкафов MPx', r'^MP (\d{3})\.(\d{2,3})$', 'HW'),
    ('Монтажная панель микроперфорированная', 'Панель монтажная микроперфорированная для шкафов MPx', r'^MP (\d{3})\.(\d{2,3}) P$', 'HW'),
    ('Боковая панель', 'Панель боковая, 2шт.', r'^SP (\d{3})\.(\d{2,3})$', 'HD'),
    ('Боковая панель из нержавеющей стали', 'Панель боковая из нержавеющей стали, 2шт.', r'^SP (\d{3})\.(\d{2,3}) S$', 'HD'),
    ('Цоколь: передние и задние элементы', 'Передние и задние элементы цоколя', r'^ZA (\d{2})\.00( v\.2| H v\.2)$', 'W'),
    ('Цоколь: боковые элементы', 'Боковые элементы цоколя, 2 шт.', r'^ZA 00\.(\d{2})( v\.2| H v\.2)$', 'D'),
]
_FRAME_RE = re.compile(r'^MF (\d{3})\.(\d{2,3})\.(\d{2,3})$')


def _dims_match(rule, fr, m):
    H, W, D = fr
    if rule == 'HW':
        return int(m.group(1)) * 10 == H and int(m.group(2)) * 10 == W
    if rule == 'HD':
        return int(m.group(1)) * 10 == H and int(m.group(2)) * 10 == D
    if rule == 'W':
        return int(m.group(1)) * 10 == W
    if rule == 'D':
        return int(m.group(1)) * 10 == D
    return False


def _compat(rows):
    """art -> список совместимых позиций: для рам — комплектующие, для комплектующих — рамы."""
    parts = []  # (art, name, role, rule, match)
    for r in rows:
        art, name = r['art'], (r.get('name') or '').strip()
        if 'RAL' in art or ' IT' in art or 'IPx' in name or 'телекоммуник' in name.lower():
            continue
        for role, nm, rx, rule in _COMPAT_ROLES:
            if name == nm:
                m = re.match(rx, art)
                if m:
                    if role == 'Дверь':
                        role = 'Дверь двухстворчатая' if m.group(3) else 'Дверь одностворчатая'
                    elif role.startswith('Цоколь'):
                        role = role.replace('Цоколь:', 'Цоколь ' + ('200 мм:' if 'H v.2' in art else '100 мм:'))
                    parts.append((art, name, role, rule, m))
                break
    frames = []
    for r in rows:
        art = r['art']
        m = _FRAME_RE.match(art)
        if not m or 'RAL' in art or ' IT' in art or (r.get('name') or '').strip() != 'Рама MF':
            continue
        fr = (int(m.group(1)) * 10, int(m.group(2)) * 10, int(m.group(3)) * 10)
        frames.append((art, fr))
    to_frame, to_part = {}, {}
    for fart, fr in frames:
        for art, name, role, rule, m in parts:
            if _dims_match(rule, fr, m):
                to_frame.setdefault(fart, []).append({'r': role, 's': art, 'n': name})
                to_part.setdefault(art, []).append({'r': 'Рама MF', 's': fart, 'n': 'Рама MF'})
    return to_frame, to_part


def items(add):
    """add(b, c, s, n, a, **kw) — функция из build.py. Возвращает число добавленных позиций."""
    if not os.path.exists(_PRICE):
        return 0
    codes = json.load(open(_CODES, encoding='utf-8')) if os.path.exists(_CODES) else {}
    rows = json.load(open(_PRICE, encoding='utf-8'))
    n = 0
    seen = set()
    to_frame, to_part = _compat(rows)
    for r in rows:
        art = r['art']
        if art in seen:
            continue
        seen.add(art)
        sec = (r.get('sec') or '').split('.')[0].strip()
        cat = _SECTION_CAT.get(sec, 'p_acc')
        a = {'group': _SECTION_NAME[cat]}
        flags = []
        dims = codes.get(art)
        # размеры из кода проверены по таблицам каталога только для серий M и S;
        # для 19-дюймовых стоек и крейтов (IBS, IPV и др.) первое число — количество юнитов U
        if dims and cat == 'p_cab' and art[:1] in ('M', 'S'):
            a.update({'h': str(dims['H']), 'w': str(dims['W']), 'd': str(dims['D'])})
        elif dims and cat == 'p_cab' and art.startswith('IBS '):
            # 19-дюймовый крейт: первое число — высота в юнитах U (1U = 44,45 мм), ширина 482,6 мм (код 48), глубина — как в коде
            u = int(art.split()[1].split('.')[0])
            a.update({'h': str(round(u * 44.45)), 'w': '483', 'd': str(dims['D'])})
        price = _num(r.get('new'))
        note = (r.get('note') or '').strip()
        st = None
        if note:
            flags.append(['warn', f'Прайс-лист: {note}.'])
        if price is None:
            st = 'Цена по запросу'
        page = dims and dims.get('page')
        url = f'{CATALOG_PDF}#page={page}' if page else PRICE_URL
        cp = to_frame.get(art) or to_part.get(art)
        add('p', cat, art, r['name'], a, u=url, p=price, st=st, f=flags or None, cp=cp or None)
        n += 1
    return n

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
import urllib.parse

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


# ---- совместимость шкафов и комплектующих Провенто ----
# Размеры в коде артикула: каждое число × 10 = мм (проверено по 168 корпусам таблиц каталога: MF, MES, MBS, SBS, AMF*, LMFI…).
# Для 19-дюймовых серий первое число — не высота в мм, поэтому по размерам их не сравниваем.
# Правила размеров (роль детали по названию):
#   дверь «Дверь…», задняя «Панель задняя», монтажная «Панель монтажная…»: H.W (высота, ширина);
#   боковая «Панель боковая…»: H.D (высота, глубина);
#   цоколь передний/задний «Передние и задние элементы цоколя»: W.00 (ширина);
#   цоколь боковой «Боковые элементы цоколя…»: 00.D (глубина).
# Серия в названии (каталог: «для шкафов MPx», «для шкафа MPV»…) сужает подбор до семейства шкафов.
# Точные комплектации из таблиц каталога (kits.json) добавляются поверх правил.
_NO_DIMS = {'IPV', 'IPP', 'IBS', 'MC', 'IG', 'MB', 'MG'}
_SERIES = {  # токен в названии детали -> семейства шкафов (по артикулу)
    'для шкафов MPx': ['MF'], 'для шкафа MPx': ['MF'],
    'для шкафа MPV': ['MPV'], 'для шкафа MPP': ['MPP'], 'для шкафа MPD': ['MPD'],
    'для шкафов MEx': ['MES', 'MEV'], 'для шкафа MEV': ['MEV'],
    'для шкафов IPx': ['IPV', 'IPP'], 'для шкафа SPx': ['SPS'], 'для шкафа SPS': ['SPS'],
    'для шкафов SES': ['SES'], 'для шкафа SES': ['SES'],
    'для коробок MBS': ['MBS', 'LMBS'],
}
_ROLE_RULES = [  # (признак в названии, роль, правило размеров)
    (lambda n: n.startswith('Дверь'), 'Дверь', 'HW'),
    (lambda n: n.startswith('Панель задняя'), 'Панель задняя', 'HW'),
    (lambda n: n.startswith('Панель монтажная'), 'Монтажная панель', 'HW'),
    (lambda n: n.startswith('Панель боковая') or n.startswith('Панель телекоммуникационная боковая'), 'Боковая панель', 'HD'),
    (lambda n: n.startswith('Передние и задние элементы цоколя'), 'Цоколь: передние и задние элементы', 'W'),
    (lambda n: n.startswith('Боковые элементы цоколя'), 'Цоколь: боковые элементы', 'D'),
]
_FRAME_NAMES = ('Рама MF', 'Шкаф компактный распределительный', 'Шкаф распределительный', 'Коробка распределительная')
_CODE3 = re.compile(r'^([A-ZА-Я]+) (\d{2,3})\.(\d{2,3})\.(\d{2,3})$')
_CODE2 = re.compile(r'^(?:[A-ZА-Я]+ )?(\d{1,3})\.(\d{1,3})(?: [A-ZА-Я]+)?(?: [vV]\.\d)?$')


def _mm(t):
    return int(t) * 10


def _role(name):
    for test, role, rule in _ROLE_RULES:
        if test(name):
            return role, rule
    return None, None


def _series_ok(name, fam):
    for token, fams in _SERIES.items():
        if token in name:
            return fam in fams
    return True


def _compat(rows):
    """art -> список совместимых позиций: для шкафов — комплектующие, для комплектующих — шкафы."""
    frames, parts = [], []
    for r in rows:
        art, name = r['art'], (r.get('name') or '').strip()
        if 'RAL' in art or ' IT' in art or 'телекоммуник' in name.lower() and not name.startswith('Панель телекоммуникационная боковая'):
            continue
        m3 = _CODE3.match(art)
        if m3 and name.startswith(_FRAME_NAMES) and m3.group(1) not in _NO_DIMS:
            frames.append((art, m3.group(1), (_mm(m3.group(2)), _mm(m3.group(3)), _mm(m3.group(4)))))
            continue
        role, rule = _role(name)
        if not role:
            continue
        m2 = _CODE2.match(art)
        if not m2:
            continue
        parts.append((art, name, role, rule, (int(m2.group(1)), int(m2.group(2)))))
    to_frame, to_part = {}, {}
    for fart, fam, (fH, fW, fD) in frames:
        for art, name, role, rule, (a, b) in parts:
            if not _series_ok(name, fam):
                continue
            if rule == 'HW':
                ok = (a * 10 == fH and b * 10 == fW)
            elif rule == 'HD':
                ok = (a * 10 == fH and b * 10 == fD)
            elif rule == 'W':
                ok = (a * 10 == fW and b == 0)
            elif rule == 'D':
                ok = (a == 0 and b * 10 == fD)
            else:
                ok = False
            if ok:
                to_frame.setdefault(fart, []).append({'r': role, 's': art, 'n': name})
                to_part.setdefault(art, []).append({'r': 'Шкаф', 's': fart, 'n': name})
    # точные комплектации из таблиц каталога
    kits_path = os.path.join(_HERE, '..', 'sources', 'brands', 'provento_el', 'kits.json')
    if os.path.exists(kits_path):
        kd = json.load(open(kits_path, encoding='utf-8'))
        for fart, comps in kd.get('kits', {}).items():
            for c in comps:
                lst = to_frame.setdefault(fart, [])
                if not any(x['s'] == c['s'] for x in lst):
                    lst.append({'r': 'По таблице каталога', 's': c['s'], 'n': c['n']})
                to_part.setdefault(c['s'], [])
                if not any(x['s'] == fart for x in to_part[c['s']]):
                    to_part[c['s']].append({'r': 'Шкаф', 's': fart, 'n': fart})
        # готовые исполнения каталога, которых нет в прайсе
        for base, info in kd.get('anchors', {}).items():
            for c in info.get('comps', []):
                lst = to_frame.setdefault(base, [])
                if not any(x['s'] == c['s'] for x in lst):
                    lst.append({'r': 'По таблице каталога', 's': c['s'], 'n': c['n']})
                to_part.setdefault(c['s'], [])
                if not any(x['s'] == base for x in to_part[c['s']]):
                    to_part[c['s']].append({'r': 'Шкаф', 's': base, 'n': base})
    # серия IF: таблица строк Технического каталога 2025 (стр. 122–124)
    ifc = os.path.join(_HERE, '..', 'sources', 'brands', 'provento_el', 'if_compat.json')
    if os.path.exists(ifc):
        for base, comps in json.load(open(ifc, encoding='utf-8'))['frames'].items():
            for c in comps:
                lst = to_frame.setdefault(base, [])
                if not any(x['s'] == c['s'] for x in lst):
                    lst.append({'r': c['r'], 's': c['s'], 'n': c['n']})
                to_part.setdefault(c['s'], [])
                if not any(x['s'] == base for x in to_part[c['s']]):
                    to_part[c['s']].append({'r': 'Шкаф', 's': base, 'n': base})
    # панели кабельного ввода MES Ex (стр. 255 каталога 2025): только однозначные строки
    cpp = os.path.join(_HERE, '..', 'sources', 'brands', 'provento_el', 'cable_panels.json')
    if os.path.exists(cpp):
        for base, e in json.load(open(cpp, encoding='utf-8')).items():
            if e['status'] != 'ok':
                continue
            pn = e['panel']
            lst = to_frame.setdefault(base, [])
            lst.append({'r': 'Панель кабельного ввода', 's': pn,
                        'n': f"{pn}, проём {e['opening']} мм, {e['qty']} шт. (каталог 2025, стр. 255)"})
            to_part.setdefault(pn, [])
            if not any(x['s'] == base for x in to_part[pn]):
                to_part[pn].append({'r': 'Шкаф', 's': base, 'n': base})
    return to_frame, to_part


def _anchor_items(add, names_in_price, to_frame):
    kits_path = os.path.join(_HERE, '..', 'sources', 'brands', 'provento_el', 'kits.json')
    if not os.path.exists(kits_path):
        return 0
    kd = json.load(open(kits_path, encoding='utf-8'))
    n = 0
    for base, info in kd.get('anchors', {}).items():
        if base in names_in_price:
            continue
        page = info.get('page')
        flags = [['info', 'Готовое исполнение из каталога 2026 (стр. %s). В прайсе этого артикула нет — цена по запросу.' % page]]
        add('p', 'p_cab', base, f"Комплектное решение {base}: {info['h']}×{info['w']}×{info['d']} мм",
            {'group': 'Готовые исполнения по каталогу', 'h': str(info['h']), 'w': str(info['w']), 'd': str(info['d'])},
            u=f'{CATALOG_PDF}#page={page}' if page else CATALOG_PDF, pg=page, p=None, st='Цена по запросу', f=flags,
            cp=to_frame.get(base) or None)
        n += 1
    return n


_ACC_MATCH = {}
_accm = os.path.join(_HERE, '..', 'sources', 'brands', 'provento_el', 'accessory_match.json')
if os.path.exists(_accm):
    _ACC_MATCH = json.load(open(_accm, encoding='utf-8'))
_CABLE_MANUAL = {}
_cpp = os.path.join(_HERE, '..', 'sources', 'brands', 'provento_el', 'cable_panels.json')
if os.path.exists(_cpp):
    for _k, _e in json.load(open(_cpp, encoding='utf-8')).items():
        if _e['status'] != 'ok':
            _CABLE_MANUAL[_k] = _e['note'] or 'строка таблицы не читается однозначно'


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
        url = f'{CATALOG_PDF}#page={page}' if page else f'https://provento-electro.ru/search/?q={urllib.parse.quote(art, safe="-_.")}'
        cp = to_frame.get(art) or to_part.get(art)
        am = _ACC_MATCH.get(art)
        if am:
            if am['status'] == 'ok':
                flags = (flags or []) + [['info', f"Тип по каталогу 2025: {am['code']} (стр. {am['page']}; {am['how']})."]]
            else:
                flags = (flags or []) + [['warn', 'Принадлежность: требуется ручная проверка по каталогу 2025 (стр. 304–306). ' + am['note']]]
        cpe = _CABLE_MANUAL.get(art)
        if cpe:
            flags = (flags or []) + [['warn', 'Панели кабельного ввода: требуется ручная проверка по каталогу (2025, стр. 255). Причина: ' + cpe]]
        add('p', cat, art, r['name'], a, u=url, p=price, st=st, f=flags or None, cp=cp or None)
        n += 1
    n += _anchor_items(add, seen, to_frame)
    return n

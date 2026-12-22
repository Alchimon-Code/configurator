"""КЭАЗ: позиции из файла пользователя и аксессуары с вкладки «Аксессуары» keaz.ru (22.12.2026)."""
import json
import re

import os as _os
K = _os.path.join(_os.path.dirname(_os.path.abspath(__file__)), '..', 'sources', 'keaz') + _os.sep
EM = json.load(open(K + 'keaz_embed.json'))
INF = json.load(open(K + 'keaz.json'))
REL = json.load(open(K + 'related.json'))
USERS = open(K + 'skus.txt').read().split()
URL = 'https://keaz.ru/catalog/product/'


def info(s):
    if s in EM:
        e = EM[s]
        return e['title'], e['base'], e['close'], (INF.get(s) or {}).get('url') or URL + s
    r = REL[s]
    return r['title'], r['base'], r['close'], r.get('url') or URL + s


def specs(s):
    sp = (INF.get(s) or {}).get('specs') or []
    return dict(sp)


def status_of(s):
    _, price, close, _ = info(s)
    if close:
        return 'Цена по запросу / снят'
    return None


def flt(x):
    return int(x) if float(x).is_integer() else float(x)


def classify(s):
    t = info(s)[0]
    sp = specs(s)
    icu = sp.get('Предельная коммутационная способность переменного тока Icu при 400АС (кА)')
    cur = sp.get('Номинальный ток In (А)')
    cur = int(cur.replace(' ', '').replace('\xa0', '')) if cur else None
    m = re.search(r'OptiMat (D\d+)(\w?)-(MR1|MR2|TM\d+|NA)', t)
    if m:
        a = {'frame': m.group(1), 'trip': m.group(3), 'cur': cur}
        if icu:
            a['icu'] = f'{icu} кА'
        return 'k_od', a
    if 'ВА57-35' in t:
        return 'k_va57', {'cur': cur, 'icu': f'{icu} кА'}
    m = re.search(r'OptiMat A-(\d+)-(S\d)-(\d)P', t)
    if m:
        return 'k_oa', {'cur': int(m.group(1)), 'size': m.group(2), 'poles': m.group(3) + 'P',
                        'icu': f'{icu} кА'}
    m = re.search(r'BM(63|125)-(\d)([BCD])(\d+)', t)
    if m:
        dc = '-DC' in t
        icu_t = sp.get('Предельная коммутационная способность постоянного тока Icu (кА)') if dc else (
            sp.get('Предельная коммутационная способность переменного тока Icu (кА)'))
        return 'k_mcb', {'series': 'BM' + m.group(1) + (' DC' if dc else ''), 'poles': m.group(2) + 'P',
                         'curve': m.group(3), 'cur': int(m.group(4)), 'icu': f'{icu_t} кА'}
    m = re.search(r'OptiDin VD63-(\d)2C(\d+)-(A|AC|АС)-', t)
    if m:
        ka = '10 кА' if '10кА' in t else '6 кА'
        return 'k_avdt', {'series': 'OptiDin VD63', 'poles': m.group(1) + 'P', 'cur': int(m.group(2)),
                          'type': 'A', 'leak': 30, 'icu': ka}
    m = re.search(r'АД12-22C(\d+)-(АC|AC)', t)
    if m:
        return 'k_avdt', {'series': 'АД12', 'poles': '2P', 'cur': int(m.group(1)), 'type': 'AC',
                          'leak': 30, 'icu': '4,5 кА'}
    m = re.search(r'OptiStart K-(A?F)-(\d+)-(\d)(\d)-\d\d-(\w\d+)', t)
    if m:
        cur, poles = int(m.group(2)), int(m.group(3))
        v = sp.get('Напряжение катушки управления (В)') or sp.get('Номинальное напряжение питания цепи управления Us (В)')
        kind = sp.get('Род тока катушки управления')
        coil = f'{v.replace("-", "–")} В {kind}'
        return 'k_km', {'series': 'OptiStart K', 'cur': cur, 'poles': f'{poles}P', 'coil': coil}
    m = re.search(r'ПМЛ-\d+-(\d+)А-(\d+)AC', t)
    if m:
        return 'k_km', {'series': 'ПМЛ', 'cur': int(m.group(1)), 'poles': '3P', 'coil': f'{m.group(2)} В AC'}
    m = re.search(r'ВР32-(\d\d)\S*-В31250-(\d+)А', t)
    if m:
        return 'k_vr', {'series': f'ВР32-{m.group(1)}', 'cur': int(m.group(2))}
    return 'k_acc_main', {'group': acc_group(s)[0]}


# ------------------------------------------------------------ аксессуары
def acc_group(s):
    """(название группы, ключ «обычно один»)"""
    t = info(s)[0]
    rules = [
        (r'^Катушка управления', 'Катушки управления (замена)', 'coil'),
        (r'^Катушка ПМЛ', 'Катушки управления (замена)', 'coil'),
        (r'^Катушка включения', 'Катушки включения', 'oncoil'),
        (r'^(Расцепитель независимый|Независимый расцепитель)', 'Независимые расцепители', 'shunt'),
        (r'^Расцепитель минимального', 'Расцепители минимального напряжения', 'uvt'),
        (r'^(Привод|Мотор-редуктор)', 'Приводы', 'drive'),
        (r'^Защелка', 'Защёлки механические', 'latch'),
        (r'^(Блок контактный|Приставка контактная)', 'Контактные блоки и приставки', None),
        (r'^Приставка', 'Приставки выдержки времени', None),
        (r'^Реле перегрузки|^Реле', 'Тепловые реле', 'relay'),
        (r'^Ограничитель', 'Ограничители перенапряжения', 'surge'),
        (r'^(Комплект контактов|Модуль свободных|Контакт )', 'Вспомогательные контакты', None),
        (r'^(Комплект зажимов|Комплект для|Расширители|Изолирующие|Крышка|Комплект межполюсных|Удлинители)',
         'Присоединение и изоляция', None),
        (r'^(Комплект механ|Комплект механизм|Блокировка|Устройство блокировки|Устройство для запирания)',
         'Блокировки', None),
        (r'^Рукоятка', 'Рукоятки', 'handle'),
        (r'^(DIN-рейка|Клемма|Шина|Наконечник)', 'Монтажные материалы (по вкладке сайта)', None),
        (r'^Адаптер', 'Адаптеры', None),
        (r'^Перемычка|^Полюс|^Контакты силовые', 'Силовые части и перемычки', None),
    ]
    for pat, label, key in rules:
        if re.search(pat, t):
            return label, key
    return 'Прочее', None


ORDER = ['Вспомогательные контакты', 'Контактные блоки и приставки', 'Приставки выдержки времени',
         'Тепловые реле', 'Независимые расцепители', 'Расцепители минимального напряжения',
         'Катушки включения', 'Приводы', 'Рукоятки', 'Защёлки механические', 'Ограничители перенапряжения',
         'Катушки управления (замена)', 'Адаптеры', 'Силовые части и перемычки', 'Присоединение и изоляция',
         'Блокировки', 'Прочее', 'Монтажные материалы (по вкладке сайта)']


def sections(skus):
    g = {}
    for a in skus:
        label, key = acc_group(a)
        g.setdefault(label, []).append(a)
    sec = [(lab, sorted(g[lab], key=lambda a: info(a)[0])) for lab in ORDER if lab in g]
    limits = []
    for lab, lst in sec:
        key = acc_group(lst[0])[1]
        if key and key not in ('handle',):
            limits.append(dict(skus=lst, max=1, label=lab.lower(), hard=False))
    return sec, limits


VR_HANDLES = {'110205': ['110453', '116625', '220705'], '103416': ['116625', '220705'],
              '103420': ['220706']}
NON_REG = ['250716', '281764', '294400', '294399']

FLAGS = {
    '341694': [('warn', 'На сайте нет цены, только «Запросить».')],
    '303835': [('info', 'По карточке это автоматический выключатель: электромагнитный расцепитель 8800 А, '
                        'Icu 65 кА при 400 В.')],
    '129817': [('err', 'Для ВР32 на два направления (2Н). Разъединители из списка — 1Н, эта рукоятка им не подходит.')],
    '116625': [('info', 'Боковая несъёмная, ВР32-31/35/37-1Н. К ВР32-39 (103420) не подходит.')],
    '244092': [('warn', 'Карточка показывает только аксессуары «РЕГ». Привод 250716, расцепитель 281764, '
                        'удлинители 294400 и расширители 294399 — без «РЕГ», совместимость подтвердите.')],
}
for s in NON_REG:
    FLAGS[s] = [('warn', 'Для OptiMat D800–D1600 (без «РЕГ»). У 244092 (D1600H-РЕГ) на карточке другие аксессуары.')]


def profile(s):
    cat = classify(s)[0]
    if cat == 'k_acc_main':
        return None
    if cat == 'k_vr':
        lst = VR_HANDLES.get(s, [])
        notes = ['Рукоятки подобраны по названиям (ВР32 одного направления, 1Н) и карточкам keaz.ru.']
        if s == '103420':
            notes.append('129817 и 116625 — для ВР32-31/35/37, к 630 А (ВР32-39) не подходят.')
        return dict(sec=[('Рукоятки', lst)], limits=[dict(skus=lst, max=1, label='рукоятка', hard=False)],
                    notes=notes)
    rel = [r['a'] for r in EM[s]['related']]
    rel = list(dict.fromkeys(rel))
    sec, limits = sections(rel)
    notes = ['Список — вкладка «Аксессуары» на keaz.ru. Ограничения «обычно один» — моё предположение, не из каталога.']
    if not rel:
        notes = ['На карточке keaz.ru аксессуары не указаны.']
    if s == '244092':
        sec.append(('Без «РЕГ» — совместимость не подтверждена', NON_REG))
        notes.append('Аксессуары без «РЕГ» показаны отдельно: на карточке 244092 их нет.')
    return dict(sec=sec, limits=limits, notes=notes)

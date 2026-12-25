"""EKF: позиции из файла пользователя, замены и аксессуары (данные ekfgroup.com, 22.12.2026)."""
import json
import re
import urllib.parse

import os as _os
E = _os.path.join(_os.path.dirname(_os.path.abspath(__file__)), '..', 'sources', 'ekf') + _os.sep
C = json.load(open(E + 'cards.json'))
P = json.load(open(E + 'ekf_price.json'))
Q = json.load(open(E + 'queue.json'))
S = json.load(open(E + 'slugs_extra.json'))
X = json.load(open(E + 'extra2.json'))
USERS = open(E + 'skus.txt').read().split()
SITE = 'https://ekfgroup.com/ru/catalog/products/'
EKF_SEARCH = 'https://ekfgroup.com/ru/search?q='

# «аксессуары» на карточках, не относящиеся к аппарату (лампы, щитки, датчики…)
JUNK = ('mcb4729', 'sb-v', 'UBA', 'sn0-', 'slwf', 'nhvi', 'pin-01', 'pb65', 'dd-ms', 'fr-ps')


def info(s):
    """название, цена, статус, ссылка"""
    p = P.get(s) or {}
    x = S.get(s) or X.get(s) or {}
    q = Q.get(s) or {}
    c = C.get(s) or {}
    name = p.get('name') or x.get('name') or q.get('name') or c.get('name')
    status = c.get('status') or x.get('status') or p.get('status') or q.get('status')
    price = p.get('rrc') or c.get('rrc') or x.get('price') or q.get('price')
    if status == 'Снята с производства':
        price = None
    slug = x.get('slug') or q.get('slug')
    url = (SITE + slug) if slug else (EKF_SEARCH + urllib.parse.quote(s, safe='-_.'))
    return name, price, status, url


REPL = {}  # артикул -> [(замена, пояснение)]
for s in USERS:
    if s.startswith('mcb4763'):
        if C[s].get('replacement'):
            REPL[s] = [(C[s]['replacement'], 'замена по карточке EKF')]
        else:
            _, _, p, i = s.split('-')[:4]
            REPL[s] = [(f'M636{p}{i}', 'кандидат по названию; официальная замена на карточке не указана')]
REPL['SL63-3-32-pro'] = [('S63332', 'замена по карточке EKF')]
REPL['mccb99-250-250m-4P'] = [
    ('mccb99C-250-250+N', 'ВА-99C 3P+N 45 кА — «похожий товар» на карточке, не прямая замена'),
    ('mccb99-4P5In250-250m', 'ВА-99М 4P 5In 35 кА — другие характеристики, не прямая замена')]
REPL['ctr-s-50-220-nc-no-p'] = [('ctr-s-50-220', 'только если нужна катушка 230 В AC (у этой — 220 В DC)')]
REPL['ctr-s-95-220-nc-no-p'] = [('ctr-s-95-220', 'только если нужна катушка 230 В AC (у этой — 220 В DC)')]
REPL['acb-45-uvr-230'] = [('acb-45-uvr-3200-6300-230ac', 'для типоразмеров 3200–6300; уточните совместимость')]

FLAGS = {
    'mccb99-3P5In400-250m': [('warn', 'Статус «Заказная», в прайсе 22.12.2026 артикула нет; цена — с сайта (API). '
                                      'Есть регулярный mccb99-400-250m, но это 10In, не прямая замена.')],
    'mccb99-250-250m-4P': [('err', 'Снят с производства.')],
    'mcb4763-6-1-25C-pro': [('warn', 'Выводимая из ассортимента.')],
    'mcb4763-6-3-32C-pro': [('warn', 'Выводимая из ассортимента.')],
    'acb-45-uvr-230': [('warn', 'По названию — расцепитель для типоразмера 2000, а ВА-45 в списке — 3200. '
                                'Карточка mccb45-3200-2500v всё же указывает его в аксессуарах. Уточните у EKF.')],
    'M636116C': [('info', 'Карточка называет следующей заменой mcb6-1-16C-av (статус пока «Регулярная»).')],
    'M636325D': [('info', 'Карточка называет следующей заменой mcb6-3-25D-av (статус пока «Регулярная»).')],
    'M636340C': [('info', 'Карточка называет следующей заменой mcb6-3-40C-av (статус пока «Регулярная»).')],
}
for s in USERS:
    if s.startswith('ctr-') and s.endswith('-p'):
        FLAGS[s] = [('err', 'КМЭп: катушка 220 В постоянного тока (DC). Для управления ~230 В AC нужна другая модель.')]
    if s.startswith('mcb4763') and C[s].get('discontinued'):
        FLAGS.setdefault(s, [('err', 'Снят с производства.')])
FLAGS['SL63-3-32-pro'] = [('err', 'Снят с производства.')]


def classify(s):
    n = info(s)[0]
    if s.startswith('mccb99') and 'ВА-99' in n:
        m = re.search(r'ВА-99([МC]|С) (\d+)/(\d+)А (\S+)(?: (\d+In))? (\d+)кА', n)
        series = 'ВА-99С' if m.group(1) in ('C', 'С') else 'ВА-99М'
        a = {'series': series, 'frame': int(m.group(2)), 'cur': int(m.group(3)), 'poles': m.group(4),
             'icu': f'{m.group(6)} кА'}
        if m.group(5):
            a['im'] = m.group(5)
        return 'e_mccb', a
    if s.startswith('mccb45'):
        return 'e_acb', {'cur': 3200}
    m = re.search(r'ВА 47-(63N|63|100) (\d)P (\d+)А \((\w)\)', n)
    if m:
        series = 'ВА 47-' + m.group(1)
        a = {'series': series, 'poles': m.group(2) + 'P', 'curve': m.group(4), 'cur': int(m.group(3))}
        return ('e_mcb100' if m.group(1) == '100' else 'e_mcb'), a
    m = re.search(r'КМЭ(п)?-\d (\d+)А (\S+) (\d+В (?:AC|DC))', n)
    if m:
        return 'e_kme', {'series': 'КМЭп' if m.group(1) else 'КМЭ', 'cur': int(m.group(2)),
                         'coil': m.group(4).replace('В', ' В'), 'contacts': m.group(3)}
    m = re.search(r'АВДТ-63N (\S+) (\d+)А характеристика (\w) (\d+)мА тип (\w+)', n)
    if m:
        return 'e_avdt', {'poles': m.group(1), 'curve': m.group(3), 'cur': int(m.group(2)),
                          'leak': int(m.group(4)), 'type': m.group(5)}
    if 'нагрузки' in n:
        m = re.search(r'(\d)P (\d+)А', n)
        return 'e_vn', {'series': 'ВН-63N' if 'ВН-63N' in n else 'ВН-63', 'poles': m.group(1) + 'P',
                        'cur': int(m.group(2))}
    return 'e_acc', {'group': 'ВА-45'}


def price_of(s):
    return info(s)[1]


# ------------------------------------------------------------ аксессуары
def mccb_profile(s):
    acc = [a for a in C[s].get('acc') or [] if not a.startswith(JUNK)]
    frame = classify(s)[1]['frame']
    if s == 'mccb99-1250-1250m':
        acc = ['mccb99m-1250-ax']
    left, right, drive, mount, other, side_r = [], [], [], [], [], []
    for a in sorted(acc, key=lambda a: (a.startswith('mccb99m-a-'), a)):
        n = info(a)[0]
        if re.search(r'Контакт', n):
            (side_r if ' правый' in n else left).append(a)
        elif 'Расцепитель' in n:
            right.append(a)
        elif 'Привод' in n or 'привод' in n:
            drive.append(a)
        elif 'Панель' in n:
            mount.append(a)
        else:
            other.append(a)
    sec = []
    if left:
        sec.append(('Контакты — левая сторона (только один)', left))
    if side_r:
        sec.append(('Контакт правого монтажа (занимает место расцепителя)', side_r))
    if right:
        sec.append(('Расцепители — правая сторона (только один)', right))
    if drive:
        sec.append(('Приводы', drive))
    if mount:
        sec.append(('Втычная / выкатная панель', mount))
    if other:
        sec.append(('Блокировки, выводы и прочее', other))
    limits = [
        dict(skus=left, max=1, label='контакт слева', hard=True),
        dict(skus=right + side_r, max=1, label='расцепитель справа', hard=True),
        dict(skus=drive, max=1, label='привод', hard=False),
        dict(skus=mount, max=1, label='панель', hard=False),
    ]
    notes = []
    if not sec:
        notes.append('На карточке выключателя аксессуары не указаны.')
        if frame == 160:
            notes.append('В инструкции EKF по установке аксессуаров габарита 160 нет.')
    else:
        notes.append('Лимиты «один контакт слева, один НР или РМН справа» — из инструкции EKF «Установка аксессуаров».')
        notes.append('Аксессуары ВА-99М не подходят к ВА-99Ме.')
    if s == 'mccb99-1250-1250m':
        notes = ['На карточке аксессуары не указаны; по инструкции EKF для 1250 есть только контакт AX.']
    return dict(sec=sec, limits=[lim for lim in limits if lim['skus']], notes=notes)


def va99c_profile(s):
    acc = [a for a in C[s].get('acc') or []]
    names = {a: info(a)[0] for a in acc}
    contacts = [a for a in acc if 'контакт' in names[a].lower()]
    rel = [a for a in acc if 'Расцепитель' in names[a]]
    drive = [a for a in acc if 'Привод' in names[a]]
    other = [a for a in acc if a not in contacts + rel + drive]
    return dict(
        sec=[('Контакты AX/AL (места QF и SD)', contacts), ('Расцепители (только один)', rel),
             ('Привод', drive), ('Прочее', other)],
        limits=[dict(skus=contacts, max=2, label='контакты', hard=True),
                dict(skus=rel, max=1, label='расцепитель', hard=True),
                dict(skus=drive, max=1, label='привод', hard=False)],
        notes=['Места установки — из инструкции EKF для ВА-99С 100–250.'])


def acb_profile():
    acc = C['mccb45-3200-2500v']['acc']
    locks = [a for a in acc if a.startswith('mbk')]
    em = ['acb-45-kv-230', 'acb-45-k-230']
    uvr = ['acb-45-uvr-230', 'acb-45-uvr-3200-6300-230ac', 'acb-45-uvr-3200-6300-400ac']
    other = [a for a in acc if a not in locks + em + uvr]
    return dict(
        sec=[('Расцепитель минимального напряжения', uvr), ('Электромагниты (запасные: в комплекте ВА-45)', em),
             ('Взаимоблокировка', locks), ('Прочее', other)],
        limits=[dict(skus=uvr, max=1, label='расцепитель', hard=False),
                dict(skus=locks, max=1, label='блокировка', hard=False)],
        notes=['В комплекте по карточке: моторный привод, независимый расцепитель, соленоид включения (220 В AC).',
               'По мастер-каталогу EKF расцепитель минимального напряжения входит в стандартную комплектацию '
               'ВА-45, кроме исполнения v2.'])


def kme_profile(s):
    acc = [a for a in C[s].get('acc') or [] if not a.startswith(JUNK)]
    g = lambda pref: sorted(a for a in acc if a.startswith(pref))
    sc, st, rel, coil = g('ctr-sc-'), g('ctr-st-'), g('rel-'), g('ctr-k-')
    lock = [a for a in acc if a in ('ctr-s-01', 'ctr-s-03')]
    other = [a for a in acc if a not in sc + st + rel + coil + lock]
    sec = []
    for t, lst in (('Контактные приставки', sc), ('Приставки выдержки времени', st), ('Тепловые реле', rel),
                   ('Блокировка для реверсивной пары', lock), ('Катушки управления (замена)', coil),
                   ('Прочее', other)):
        if lst:
            sec.append((t, lst))
    notes = ['Список — с карточки EKF. Сколько приставок ставится одновременно, на карточке не указано.']
    if not acc:
        notes = ['На карточке аксессуары не указаны.']
        if s.endswith('-p'):
            notes.append('У КМЭп катушка постоянного тока — аксессуары от КМЭ переменного тока не переносите без проверки.')
    return dict(sec=sec, limits=[dict(skus=rel, max=1, label='тепловое реле', hard=True),
                                 dict(skus=coil, max=1, label='катушка', hard=False)], notes=notes)


def modular_profile(s):
    acc = [a for a in C[s].get('acc') or [] if not a.startswith(JUNK)]
    return dict(sec=[('Зажимы на DIN-рейку', acc)] if acc else [], limits=[],
                notes=['На карточке из аксессуаров — только зажимы на DIN-рейку.'] if acc
                else ['На карточке аксессуары не указаны.'])


def profile(s):
    cat = classify(s)[0]
    if cat == 'e_mccb':
        return va99c_profile(s) if 'ВА-99C' in info(s)[0] else mccb_profile(s)
    if cat == 'e_acb':
        return acb_profile()
    if cat == 'e_kme':
        return kme_profile(s)
    if cat in ('e_mcb', 'e_mcb100', 'e_avdt', 'e_vn'):
        return modular_profile(s)
    return None


ALT = ['M636110B', 'M636110C', 'M636116C', 'M636116D', 'M636120B', 'M636120C', 'M636120D', 'M636125B',
       'M636125C', 'M636132C', 'M636316C', 'M636325C', 'M636325D', 'M636332B', 'M636332C', 'M636332D',
       'M636340B', 'M636340C', 'mccb99C-250-250+N', 'mccb99-4P5In250-250m', 'mccb99-400-250m',
       'ctr-s-50-220', 'ctr-s-95-220']


def acc_flags(a):
    fl = []
    if re.match(r'mccb99m-a-\d', a):
        fl.append(('info', 'Артикул «a-…» дублирует позицию по габариту — сравните исполнение и статус.'))
    if a == 'acb-45-uvr-230':
        fl += FLAGS[a]
    return fl

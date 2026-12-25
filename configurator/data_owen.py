# -*- coding: utf-8 -*-
"""ОВЕН (owen.ru) и MEYERTEC (meyertec.ru): полный каталог, ПЛК/СПК/ПР, модули Мх210/Мх110/ПРМ,
панели оператора, ТРМ, ПЧВ, БП, клеммы, арматура и датчики."""
import gzip
import json
import os
import re
import urllib.parse

_BASE = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'owen')
_CAT_PATH = os.path.join(_BASE, 'owen_catalog.json.gz')
_PLC_PATH = os.path.join(_BASE, 'plc_db.json')
BRAND = 'o'

CATS_EXTRA = [
    ('o_plc', 'ОВЕН: ПЛК и панельные контроллеры'),
    ('o_pr', 'ОВЕН: программируемые реле и модули ПРМ'),
    ('o_io', 'ОВЕН: модули ввода-вывода Мх210 / Мх110'),
    ('o_hmi', 'ОВЕН: панели оператора и индикаторы'),
    ('o_kip', 'ОВЕН: ТРМ, регуляторы и контроллеры ОВиК'),
    ('o_comm', 'ОВЕН: блоки питания, шлюзы, модемы и связь'),
    ('o_drive', 'ОВЕН: преобразователи частоты ПЧВ и приводы'),
    ('o_term', 'ОВЕН и MEYERTEC: клеммы, кнопки, реле и арматура'),
    ('o_sens', 'ОВЕН: датчики температуры, давления, уровня, влажности'),
]

_ST_MAP = {'S': None, 'Z': 'Заказная', 'D': 'Снят с производства'}

_RE_TERM_GRP = re.compile(
    r'meyertec|mt-|клемм|кнопк|ламп|переключат|пьезокнопк|колодк|колонн|уус|реле|дру|dru|tb\d|'
    r'маркировк|адаптер.*клемм|держатель предохр|pyf|sz\d|sm\d|sp\d|sb\d|rp\d|rp-|rpn|rpt|rv|kt\d|'
    r'mhb|mtb|mt22|mt67|mcb|узд|ттр|bdr|hd-|ssr|сигнал|пост управлен|переключ|гриб|тумблер|фурнитур|'
    r'контакт.*блок|блок.*контакт|светосигнальн|звонок|сирена|зуммер',
    re.I,
)
_RE_SENS_GRP = re.compile(
    r'^дтс|^птс|^ртс|^рт100|^дтп|^кдтс|^пд\d|^пду|^пвт|^ду\b|^рсу|^емкостн|^индуктивн|^оптическ|'
    r'^вб\d|^вду|^гз\.|^чехлы|^стержень|^св01|^б\.х\.|^нпт-|^3ххх\s*n[tт]c|^ph|^рнм|^буферн|'
    r'^термо|^преобраз.*давл|^датчик|^уровн|^рефрактометр|^прокладк|^пластин.*ввода|^гильз|'
    r'exi|exd|hart|дспвт|пд100|пд150|пд180|пд200',
    re.I,
)
_RE_KIP_GRP = re.compile(
    r'трм|ктр|суна|мпр|космастер|си\d|цифровые индикатор|счётчик|счетчик|таймер|тахометр|расходомер|'
    r'регулятор|измерител|ипт|ипп|мск|бкм|сау|бус|блок управления|освещен|вентиляц|микроклимат|'
    r'кму|пид|мсд|рсу|ут24|ут1|овен\s*ут',
    re.I,
)
_RE_COMM_GRP = re.compile(
    r'^бп|^ибп|^пм\d|^мкон|^ас\d|^екон|^ек|^модем|^роутер|^коммутатор|^sfp|^преобр.*интерфейс|'
    r'кабел.*плк|кабель для|аккумулятор|делитель напряж|мкэш|антенн|rs-?485|ethernet|опции расширен|'
    r'scada|opm|пре1|пмк',
    re.I,
)
_RE_DRIVE_GRP = re.compile(r'пчв|vfd|частотн|привод|тормозн.*резистор|дроссель|фильтр.*пчв|пульт.*пчв', re.I)


def _classify(grp, wname, fname):
    gl = grp.lower()
    wl = wname.lower()
    # 1. ПЛК и панельные контроллеры
    if (wl.startswith(('плк', 'спк')) or gl.startswith(('плк', 'спк')) or
            'программируемый логический контроллер' in fname.lower()):
        if not wl.startswith(('кабел', 'кк-', 'адаптер', 'карта')):
            return 'o_plc'
    # 2. Программируемые реле и модули расширения ПРМ
    if (wl.startswith(('пр100', 'пр102', 'пр103', 'пр200', 'пр205', 'пр225', 'прм-', 'пр-ип')) or
            re.match(r'^пр(?:100|102|103|200|205|225|м-|-ип)|^аксессуары пр\b', gl)):
        return 'o_pr'
    # 3. Модули ввода-вывода Мх210 / Мх110
    if wl.startswith(('мв210', 'му210', 'мк210', 'мэ210', 'мв110', 'му110', 'мк110', 'мэ110')) or \
       gl.startswith(('мв210', 'му210', 'мк210', 'мэ210', 'мв110', 'му110', 'мк110', 'мэ110')):
        return 'o_io'
    # 4. Панели оператора
    if wl.startswith(('сп307', 'сп310', 'сп315', 'вп110', 'ип320', 'сми2', 'сми1')) or gl.startswith(('сп3', 'вп110', 'ип320', 'сми')):
        return 'o_hmi'
    # 5. ПЧВ / приводы
    if _RE_DRIVE_GRP.search(grp) or wl.startswith(('пчв', 'vfd')):
        return 'o_drive'
    # 6. БП, ИБП, шлюзы, связь
    if _RE_COMM_GRP.search(grp) or wl.startswith(('бп', 'ибп', 'пм210', 'пм01', 'мкон', 'ас3', 'ас4', 'ас5', 'ас6')):
        return 'o_comm'
    # 7. ТРМ и КИПиА
    if _RE_KIP_GRP.search(grp) or wl.startswith(('трм', '2трм', '4трм', 'ктр', 'суна', 'мпр', 'си8', 'си30', 'си130')):
        return 'o_kip'
    # 8. Датчики (проверяем до клемм, т.к. встречаются кабели/разъёмы для датчиков)
    if _RE_SENS_GRP.search(grp) or wl.startswith(('дтс', 'дтп', 'пд100', 'пд150', 'пд180', 'пд200', 'пду', 'пвт', '2дтп', '2дтс')):
        return 'o_sens'
    # 9. Клеммы, кнопки, реле, MEYERTEC и арматура
    if _RE_TERM_GRP.search(grp) or _RE_TERM_GRP.search(fname):
        return 'o_term'
    # Запасной разбор по полному названию
    fl = fname.lower()
    if any(k in fl for k in ('термопреобразователь', 'термопар', 'датчик', 'преобразователь давления', 'сигнализатор уровня', 'влажност')):
        return 'o_sens'
    if any(k in fl for k in ('регулятор', 'измеритель', 'счётчик', 'счетчик', 'таймер', 'индикатор')):
        return 'o_kip'
    if any(k in fl for k in ('блок питания', 'источник питания', 'преобразователь интерфейс', 'шлюз', 'коммутатор')):
        return 'o_comm'
    return 'o_term'


def _load_plc_db():
    if not os.path.exists(_PLC_PATH):
        return {'controllers': [], 'io': [], 'psus': [], 'extras': []}
    return json.load(open(_PLC_PATH, encoding='utf-8'))


def items(add):
    if not os.path.exists(_CAT_PATH):
        return 0
    cat_data = json.load(gzip.open(_CAT_PATH, 'rt', encoding='utf-8'))
    plc_db = _load_plc_db()

    ctrl_by_s = {c['s']: c for c in plc_db['controllers']}
    io_by_s = {m['s']: m for m in plc_db['io']}
    psu_by_s = {p['s']: p for p in plc_db['psus']}

    n = 0
    for art, wname, mod, fname, price, sc, grp, slug in cat_data.get('rows', []):
        cat = _classify(grp, wname, fname)
        is_meyer = 'meyertec' in grp.lower() or grp.lower().startswith('mt-')
        base_name = (fname or wname).strip()
        if wname and wname not in base_name:
            base_name = f'{base_name} {wname}'
        if mod and mod not in ('63',) and mod not in base_name and re.match(r'^[MМ]\d{2}$', mod):
            base_name = f'{base_name} [{mod}]'
        suffix = ', MEYERTEC (ОВЕН)' if is_meyer else ', ОВЕН'
        full_name = base_name if 'ОВЕН' in base_name.upper() or 'OWEN' in base_name.upper() else base_name + suffix

        series = re.sub(r'^MEYERTEC · ', '', grp).strip() or None
        a = {'series': series}
        if cat == 'o_sens':
            a['group'] = series
        elif cat == 'o_term' and is_meyer:
            a['group'] = 'MEYERTEC'
        else:
            a['group'] = series

        if art in ctrl_by_s:
            c = ctrl_by_s[art]
            a['env'] = c['env']
            a['bus'] = c['bus']
            a['pwr'] = c['pwr']
            if c['scr']:
                a['scr'] = c['scr']
            if c['di'] or c['fdi']:
                a['di'] = c['di'] + c['fdi']
            if c['do']:
                a['do'] = c['do']
            if c['out_t']:
                a['out_t'] = c['out_t']
            if c['ai']:
                a['ai'] = c['ai']
            if c['ao']:
                a['ao'] = c['ao']
            if c['kind'] == 'spk':
                a['group'] = 'СПК'
            elif c['kind'] == 'pr':
                a['group'] = wname.split('-')[0]
            else:
                a['group'] = wname.split('-')[0]
        elif art in io_by_s:
            m = io_by_s[art]
            a['io_type'] = m['io_type']
            a['bus'] = {'eth': 'Ethernet', '485': 'RS-485', 'prm': 'Шина ПР'}.get(m['bus'], m['bus'])
            a['ch'] = m['ch']
            if m['di']:
                a['di'] = m['di']
            if m['do']:
                a['do'] = m['do']
            if m['out_t']:
                a['out_t'] = m['out_t']
            if m['ai']:
                a['ai'] = m['ai']
            if m['ao']:
                a['ao'] = m['ao']
        elif art in psu_by_s:
            pinfo = psu_by_s[art]
            a['pwr'] = '=24 В'
            a['cur'] = pinfo['cur']
            a['group'] = 'БП =24 В'

        url = f'https://owen.ru/product/{slug}' if slug else f'https://owen.ru/search?q={urllib.parse.quote(art, safe="-_.")}'
        st = _ST_MAP.get(sc)
        if price is None:
            st = st or 'Цена по запросу'

        pkey = None
        if art in ctrl_by_s:
            c = ctrl_by_s[art]
            if c['kind'] in ('plc', 'spk') and c['bus'] == 'Ethernet':
                pkey = 'o:plc_eth'
            elif c['kind'] == 'plc' and c['bus'] == 'RS-485':
                pkey = 'o:plc_485'
            elif c['kind'] == 'pr' and c['prm_max'] > 0:
                pkey = 'o:pr_exp'

        add(BRAND, cat, art, full_name, a, p=price, st=st, u=url, pr=wname or None, k=pkey)
        n += 1
    return n


def accessories(add_acc, PROF, convert_profile):
    """Создаёт профили совместимости для ПЛК210/200/СПК (Мх210), ПЛК110/160 (Мх110) и ПР (ПРМ)."""
    plc_db = _load_plc_db()
    if not plc_db['io'] and not plc_db['psus']:
        return 0

    def reg(rec, desc=None):
        s = rec['s']
        key = f'{BRAND}:{s}'
        nm = f"{rec.get('w', '')} — {desc or rec.get('desc') or rec.get('n', '')}, ОВЕН".strip(' —')
        url = f"https://owen.ru/product/{rec['slug']}" if rec.get('slug') else f"https://owen.ru/search?q={urllib.parse.quote(s, safe='-_.' )}"
        add_acc(key, n=nm, p=rec.get('p'), u=url)
        return s

    eth_di = [reg(m) for m in plc_db['io'] if m['bus'] == 'eth' and m['io_type'] in ('DI', 'DO', 'DI/DO')]
    eth_an = [reg(m) for m in plc_db['io'] if m['bus'] == 'eth' and m['io_type'] in ('AI', 'AO', 'MEAS')]
    rs_di = [reg(m) for m in plc_db['io'] if m['bus'] == '485' and m['io_type'] in ('DI', 'DO', 'DI/DO')]
    rs_an = [reg(m) for m in plc_db['io'] if m['bus'] == '485' and m['io_type'] in ('AI', 'AO')]
    prm_all = [reg(m) for m in plc_db['io'] if m['bus'] == 'prm']
    psu_all = [reg(p, f"Блок питания {p['w']} ({p['watts']} Вт, {p['cur']} А, =24 В)") for p in plc_db['psus']]
    ext_hmi = [reg(e, e['n']) for e in plc_db['extras']]

    PROF['o:plc_eth'] = convert_profile(BRAND, {
        'sec': [
            ('Модули дискретного ввода/вывода Мх210 (Ethernet)', eth_di),
            ('Модули аналогового ввода/вывода Мх210 (Ethernet)', eth_an),
            ('Блоки питания =24 В (DIN-рейка)', psu_all),
            ('Шлюзы OwenCloud и панели оператора', ext_hmi),
        ],
        'limits': [],
        'rules': [],
        'notes': ['Модули Мх210 подключаются по Ethernet (Modbus TCP / OwenCloud). Подбирайте БП =24 В с запасом мощности 25–30%.'],
    })
    PROF['o:plc_485'] = convert_profile(BRAND, {
        'sec': [
            ('Модули дискретного ввода/вывода Мх110 (RS-485)', rs_di),
            ('Модули аналогового ввода/вывода Мх110 (RS-485)', rs_an),
            ('Блоки питания =24 В (DIN-рейка)', psu_all),
            ('Шлюзы OwenCloud и панели оператора', ext_hmi),
        ],
        'limits': [],
        'rules': [],
        'notes': ['Модули Мх110 подключаются по RS-485 (Modbus RTU / ОВЕН), до 32 устройств в одном сегменте без повторителя.'],
    })
    PROF['o:pr_exp'] = convert_profile(BRAND, {
        'sec': [
            ('Модули расширения ПРМ (внутренняя шина)', prm_all),
            ('Блоки питания =24 В (DIN-рейка)', psu_all),
            ('Шлюзы OwenCloud и интерфейсы', [e['s'] for e in plc_db['extras'] if e['w'] in ('ПМ210-24', 'ПМ210-230', 'ПР-ИП485')]),
        ],
        'limits': [
            {'skus': prm_all, 'max': 2, 'label': 'модулей расширения ПРМ по внутренней шине', 'hard': True},
        ],
        'rules': [],
        'notes': ['К ПР200, ПР205, ПР225, ПР102 и ПР103 можно подключить до 2 модулей расширения ПРМ по внутренней шине (при совпадении напряжения питания).'],
    })
    return 3


def plc_wizard_data():
    """Компактная таблица для мастеров «Подбор ПЛК ОВЕН» и «Конфигуратор сигналов»."""
    return _load_plc_db()

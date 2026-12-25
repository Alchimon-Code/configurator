"""Загружает официальный прайс-лист IEK (https://www.iek.ru/products/price/),
объединяет с сохранёнными карточками cards.jsonl (прямые URL iek.ru и характеристики),
классифицирует позиции по разделам конфигуратора и сохраняет sources/brands/iek/iek_catalog.json.gz.

Использование:
    py -3 sources/brands/iek/fetch_iek_price.py
    # или с заранее скачанным ZIP-архивом:
    $env:IEK_PRICE_ZIP="C:\\path\\to\\price-IEK.zip"; py -3 sources/brands/iek/fetch_iek_price.py
"""
import gzip
import io
import json
import os
import re
import sys
import urllib.parse
import urllib.request
import xml.etree.ElementTree as ET
import zipfile
from collections import Counter

DIR = os.path.dirname(os.path.abspath(__file__))
CARDS_PATH = os.path.join(DIR, 'cards.jsonl')
OUT_PATH = os.path.join(DIR, 'iek_catalog.json.gz')
PRICE_PAGE = 'https://www.iek.ru/products/price/'

# Раздел на сайте iek.ru -> раздел конфигуратора (для fallback из cards.jsonl)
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

_SKIP_BRANDS_RE = re.compile(r'\b(ONI|FEREKS|LEDEL)\b', re.I)

_ACC_WORDS_RE = re.compile(
    r'доп\.?\s*контакт|блок[- ]?контакт|контакт\s+(?:состояния|аварийн|доп|вспомог|сигнал|к\s)|'
    r'независим(?:ый|ого)\s+расцепител|расцепител[ья]\s+(?:минимальн|независим|максимальн)|'
    r'привод\s+(?:ручн|электромагн|моторн|поворотн|дистанцион)|приставк[аи]\s|'
    r'рукоятк[аи]\s|блокировк[аи]\s|замок\s|переходник|адаптер\s|крышк[аи]\s|'
    r'заглушк[аи]\s|кожух\s|перегородк|шина\s+(?:соединит|гребенч|нулев)|гребенк|кронштейн|'
    r'монтажн(?:ая|ый)\s+панел|скоб[аы]\s|держател|клемм[аы]\s+для|'
    r'катушк[аи]\s+управлен|вводн(?:ое|ой)\s+устройств|щиток\s+защит|'
    r'рамк[аи]\s|основан(?:ие|ия)\s|фиксатор|маркер|прокладк|сальник|болтов|'
    r'винт\s|гайк|шайб|наконечник|защитн(?:ый|ая)\s+экран|пластрон',
    re.I,
)

_POLES_RE = re.compile(r'(?<!\w)([1-4])\s*(?:P|П|Р)(?:\+N)?(?!\w)', re.I)
_CUR_RE = re.compile(r'(?<!\d)(\d+(?:[.,]\d+)?)\s*(?:А|A)(?!\w)', re.I)
_CURVE_RE = re.compile(r'(?:^|\s|\()([BCDKZ])(?:\s|\)|$|\d{1,3}\s*[АA])')
_ICU_RE = re.compile(r'(\d+(?:[.,]\d+)?)\s*(?:кА|kA)', re.I)
_LEAK_RE = re.compile(r'(\d+(?:[.,]\d+)?)\s*(?:мА|mA)', re.I)
_IP_RE = re.compile(r'\bIP\s*([0-6][0-9])', re.I)
_DIM3_RE = re.compile(r'(\d{2,4})\s*[xхXХ*×]\s*(\d{2,4})\s*[xхXХ*×]\s*(\d{2,4})\s*(?:мм|mm)?')
_COIL_RE = re.compile(r'(?:(\d{2,3})\s*(?:В|V)\s*(AC|DC|АС|ДС|/AC|/DC))|(AC|DC)\s*(\d{2,3})\s*(?:В|V)', re.I)
_RANGE_RE = re.compile(r'(\d+(?:[.,]\d+)?)\s*[-–]\s*(\d+(?:[.,]\d+)?)\s*(?:А|A)\b')
_MOD_RE = re.compile(r'(\d+)\s*(?:мод|м\b)', re.I)

_MM = {'h': ['Высота, мм', 'Высота'], 'w': ['Ширина, мм', 'Ширина'], 'd': ['Глубина, мм', 'Глубина']}
_CM = {'h': 'Высота, см', 'w': 'Ширина, см', 'd': 'Глубина, см'}


def _num(s):
    m = re.search(r'\d+(?:[.,]\d+)?', str(s or ''))
    return float(m.group(0).replace(',', '.')) if m else None


def _price(s):
    if s is None:
        return None
    txt = str(s).strip().replace('\xa0', '').replace(' ', '').replace(',', '.')
    if not txt:
        return None
    try:
        v = float(txt)
    except ValueError:
        return None
    if v <= 0 or v > 1e8:
        return None
    return round(v, 2)


def _norm_sku(s):
    return (s or '').strip().upper().replace(' ', '')


def _download_zip():
    env_zip = os.environ.get('IEK_PRICE_ZIP')
    if env_zip and os.path.exists(env_zip):
        print(f'Чтение локального архива: {env_zip} ({os.path.getsize(env_zip):,} байт)')
        return open(env_zip, 'rb').read()
    data = urllib.parse.urlencode({'submit': 'cкачать прайс-лист'}).encode('utf-8')
    req = urllib.request.Request(
        PRICE_PAGE,
        data=data,
        headers={
            'User-Agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36',
            'Content-Type': 'application/x-www-form-urlencoded',
            'Referer': PRICE_PAGE,
        },
    )
    print(f'Скачивание прайс-листа с {PRICE_PAGE} ...')
    with urllib.request.urlopen(req, timeout=120) as resp:
        raw = resp.read()
    print(f'Скачано {len(raw):,} байт')
    return raw


def _load_cards():
    out = {}
    if not os.path.exists(CARDS_PATH):
        return out
    with open(CARDS_PATH, encoding='utf-8') as f:
        for line in f:
            try:
                c = json.loads(line)
            except Exception:
                continue
            art = (c.get('article') or '').strip()
            if not art:
                continue
            ns = _norm_sku(art)
            if ns not in out:
                out[ns] = c
    print(f'Карточек cards.jsonl загружено: {len(out)}')
    return out


def _card_attrs(card):
    opts = card.get('options') or {}
    a = {}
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
            a[k] = str(int(round(v)))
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
        cn = _num(cur_s)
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
    return a


def _classify(sku, name, card_url=None):
    nl = name.lower()
    su = sku.upper()
    is_acc = bool(_ACC_WORDS_RE.search(name))

    # ITK телеком / СКС — отделяем до электрощитов
    if re.search(r'\bITK\b', name, re.I) or re.search(r'патч[- ]?(?:корд|панел)|оптическ|кросс\s|rj[- ]?45|sfp|телеком|19"|19\s*дюйм', nl):
        return 'i_tele'

    # Явные корпуса / щиты / боксы (не телеком)
    if (re.search(r'\b(ЩРН|ЩРВ|ЩУ|ЩУРН|ЩУРВ|ЩМП|ЩРНМ|ВРУ|ЩС|ШРС|TEKFOR|ЩК|ЩО|ЩРП|КМПН|КМН|ЩКМ)\b', nl, re.I)
            or re.search(r'\bбокс\s+(?:пластик|навесн|встраив|модульн|для|ip|под\s)|корпус\s+(?:металлич|пластик|щит|шкаф|модульн|сборн|распред|вру|учета|учёта|ip\d\d)|шкаф\s+(?:учет|учёт|распред|металлич|навесн|напольн|автоматик)', nl, re.I)):
        if not re.search(r'клемм|под\s+кноп|пост\s+кноп|розетк|подрозет|коробк|оболочк.*для\s+кми', nl):
            return 'enc'

    # Модульные аппараты (отсекаем аксессуары)
    if not is_acc:
        # АВДТ / дифавтомат
        if re.search(r'\bавдт\b|дифавтомат|дифф\.?\s*авт|автомат.*дифференц', nl) or re.search(r'\bAR-D\d|\bAD-?\d', su):
            return 'avdt'
        # ВДТ / УЗО
        if re.search(r'\bвдт\b|\bузо\b|выкл\.?\s*дифференц|устр.*дифф', nl) or re.search(r'\bAR-R\d', su):
            return 'uzo'
        # УЗИП / ОПС
        if re.search(r'\bузип\b|\bопс\d|\bопн\b|ограничит.*перенапряж|разрядник', nl) or re.search(r'^AR-SP', su):
            return 'surge'
        # Воздушные автоматические выключатели
        if re.search(r'\bва44\b|\bва04\b|воздушн(?:ый|ые)\s+(?:авт|выкл)|\bэлектрон\s+м\b', nl):
            return 'acb'
        # Силовые автоматические выключатели (MCCB)
        if re.search(r'\bва88\b|\bва53\b|\bва55\b|\bва57\b|\bва51\b|\bва52\b|\bва50\b|\bа37\d\d|в\s+литом\s+корпус|силов(?:ой|ые)\s+авт', nl) or re.search(r'^AR-T[12]\d|^AR-C\d|^AR-M\d{2}-', su):
            return 'mccb'
        # Модульные автоматические выключатели (MCB)
        if (re.search(r'\bва47\b|авт\.?\s*выкл\.?\s*(?:m06|m10|m15|s06|ва47|tx3|rx3|dx3|b06|karat|armat|m03|m04)|'
                      r'модульн.*авт\.?\s*выкл|\bm06n\b|\bm10n\b|\bm15n\b|\bs06n\b|\bm04n\b|\btx3\b|\brx3\b|\bdx3\b|\barmat\s+авт', nl)
                or re.search(r'^AR-M0[46]|^AR-M1[05]|^MVA|^AR-S06', su)):
            return 'mcb'
        # Выключатели нагрузки / разъединители
        if re.search(r'\bвн-?\d|\bвнк\b|выкл\.?\s*нагрузк|выключатель\s+нагрузки|разъединит|\bвр32\b|\bре19\b|\bпвр\b', nl):
            return 'vn'
        # Контакторы / пускатели
        if re.search(r'\bкми\b|\bкти\b|\bкмэ\b|\bпмл\b|\bкм-?\d|\bкма\b|\bкт-?\d|контактор|пускатель', nl) and not re.search(r'оболочк|корпус\s+для', nl):
            return 'km'
        # Реле
        if re.search(r'\bрти\b|\bрэк\b|\bрэп\b|\bрпл\b|\bрн-?\d|\bрнпп\b|\bркф\b|\bрв-?\d|\bрп-?\d|\bртт\b|\bром\b|\bфр-?\d|реле\s', nl):
            return 'relay'
        # Блоки питания
        if re.search(r'блок\s+питан|источник\s+питан|\bбп-?\d|\bdr-\d|\bps-\d|импульсн.*питан', nl):
            return 'psu'
        # Измерение / учет / ТТ
        if re.search(r'амперметр|вольтметр|частотомер|ваттметр|трансформатор\s+тока|\bтти\b|\bтт-?\d|счетчик|счётчик|мультиметр|измеритель', nl):
            return 'meas'

    # Автоматизация и электродвигатели
    if re.search(r'частотн.*преобр|\bпч\b|софтстарт|\bупп\b|\bплк\b|контроллер|энкодер|датчик|панель\s+оператор|\bhmi\b|устройств.*плавн|эл\.?\s*двиг|электродвигат', nl):
        return 'i_auto'

    # Кнопки / посты / светосигнальная
    if re.search(r'кнопк|переключат|лампа\s+сигн|арматур.*сигн|светосигн|пост\s+кноп|сирен|маяк|оповещат|индикатор|кулачков|перекл\.?\s*кулачк|\bae\b|\bad22\b|\blay|\bпке\b|\bпку\b|\bппс\b', nl):
        if not re.search(r'бытов|etika|valena|inspiria|quteo|oktava|kvarta|brite|skandy|forte|рамк', nl):
            return 'i_switch'

    # Fallback по разделу cards.jsonl
    if card_url and '/products/catalog/' in card_url:
        sec = card_url.split('/products/catalog/', 1)[-1].split('/')[0]
        if sec in SECTION:
            return SECTION[sec]

    # Свет
    if re.search(r'светильник|прожектор|ламп[аы]\b|опор[аы]\s|кронштейн.*опор|светодиод|\bled\b|фонар|треков|лент[аы]\s+светод|драйвер.*светод|панель\s+дво', nl):
        return 'i_light'

    # Кабельная продукция / СИП / муфты / шинопроводы
    if re.search(r'муфт[аы]\s|наконечник|гильз[аы]\s|арматур.*сип|зажим\s+(?:прокал|анкерн|поддерж|ответв|соединит)|кап[аы]\s+термо|термоусаж|трубка\s+термо|\besca\b|\barma2l\b|шинопровод|сип\b|кабел[ья]\s', nl):
        if not re.search(r'кабель[- ]?канал|лоток|стяжк|хомут|маркер', nl):
            return 'i_cable'

    # Электромонтажные изделия
    if re.search(r'кабель[- ]?канал|лоток|гофр|труб[аы]\s|клемм|шин[аы]\b|дин[- ]?рейк|din[- ]?рейк|стяжк|хомут|маркер|этикетк|сальник|подрозетн|коробк[аи]\s+(?:распред|расп\.|монтаж|распаяч|ответв)|инструмент|изолент|заглушк.*кабел|профиль\s+перфор|armafix|секц(?:ия|\.)\s|поворот\s+лестн|подвес\s+потол|болт\s+с\s|\bformat\s', nl):
        return 'i_mount'

    # ЭУИ / розетки / удлинители
    if re.search(r'розетк|\bроз\.?\s|выключ.*(?:1-кл|2-кл|3-кл|проходн|карточ|быт)|удлинит|вилк[аи]\s|разъем|колодк.*сетев|сетев.*фильтр|тройник|рамк[аи]\s|inspiria|etika|valena|quteo|structura|oktava|кварта|октава|форте|brite|skandy|forte&piano|karat.*роз', nl):
        return 'i_elec'

    if is_acc or re.search(r'модульн|на\s+din|звонок\s|гребенк|плавкая\s+вставка', nl):
        return 'i_modul'

    return 'i_other'


def _series_of(name):
    for pat, ser in (
        (r'\bM06N\b', 'ARMAT M06N'),
        (r'\bM10N\b', 'ARMAT M10N'),
        (r'\bM15N\b', 'ARMAT M15N'),
        (r'\bS06N\b', 'ARMAT S06N'),
        (r'\bR10N\b', 'ARMAT R10N'),
        (r'\bR06N\b', 'ARMAT R06N'),
        (r'\bD10N\b', 'ARMAT D10N'),
        (r'\bВА47-29\b', 'ВА47-29'),
        (r'\bВА47-60\b', 'ВА47-60'),
        (r'\bВА47-100\b', 'ВА47-100'),
        (r'\bВА47-150\b', 'ВА47-150'),
        (r'\bВА88\b', 'ВА88'),
        (r'\bВА53\b', 'ВА53'),
        (r'\bВА55\b', 'ВА55'),
        (r'\bВА57\b', 'ВА57'),
        (r'\bАВДТ-?32\b', 'АВДТ32'),
        (r'\bАВДТ-?34\b', 'АВДТ34'),
        (r'\bАВДТ-?32М\b', 'АВДТ32М'),
        (r'\bАВДТ-?32ЕМ\b', 'АВДТ32ЕМ'),
        (r'\bАВДТ-?32L\b', 'АВДТ32L'),
        (r'\bВД1-63\b', 'ВД1-63'),
        (r'\bВД1-63S\b', 'ВД1-63S'),
        (r'\bВН-32\b', 'ВН-32'),
        (r'\bВН-63\b', 'ВН-63'),
        (r'\bКМИ\b', 'КМИ'),
        (r'\bКТИ\b', 'КТИ'),
        (r'\bКМЭ\b', 'КМЭ'),
        (r'\bРТИ\b', 'РТИ'),
        (r'\bРЭК\b', 'РЭК'),
        (r'\bОПС1\b', 'ОПС1'),
        (r'\bЩРНМ\b', 'ЩРНМ'),
        (r'\bЩРН\b', 'ЩРН'),
        (r'\bЩРВ\b', 'ЩРВ'),
        (r'\bЩМП\b', 'ЩМП'),
        (r'\bЩУРН\b', 'ЩУРН'),
        (r'\bЩУ\b', 'ЩУ'),
        (r'\bTEKFOR\b', 'TEKFOR'),
        (r'\bKARAT\b', 'KARAT'),
        (r'\bARMAT\b', 'ARMAT'),
        (r'\bGENERICA\b', 'GENERICA'),
        (r'\bRX3\b', 'RX3'),
        (r'\bTX3\b', 'TX3'),
        (r'\bDX3\b', 'DX3'),
    ):
        if re.search(pat, name, re.I):
            return ser
    return None


def _extract_attrs(name, cat, base_attrs):
    a = dict(base_attrs) if base_attrs else {}
    if 'series' not in a:
        ser = _series_of(name)
        if ser:
            a['series'] = ser
    if 'poles' not in a:
        m = _POLES_RE.search(name)
        if m:
            a['poles'] = f'{m.group(1)}P'
    if 'cur' not in a and cat in ('mcb', 'avdt', 'uzo', 'mccb', 'acb', 'vn', 'km', 'surge'):
        m = _CUR_RE.search(name)
        if m:
            v = float(m.group(1).replace(',', '.'))
            if 0 < v <= 6300:
                a['cur'] = int(v) if v.is_integer() else v
    if 'curve' not in a and cat in ('mcb', 'avdt'):
        # Ищем "1P C 16А", "C16", "(C)"
        m = re.search(r'(?:\b[1-4]P\s+([BCDKZ])\s+\d|\b([BCDKZ])\s*(\d{1,3}(?:[.,]\d)?)\s*[АA]\b|\(([BCDKZ])\))', name)
        if m:
            a['curve'] = m.group(1) or m.group(2) or m.group(4)
    if 'icu' not in a and cat in ('mcb', 'avdt', 'mccb', 'acb'):
        m = _ICU_RE.search(name)
        if m:
            a['icu'] = m.group(1).replace('.', ',') + ' кА'
    if 'leak' not in a and cat in ('avdt', 'uzo'):
        m = _LEAK_RE.search(name)
        if m:
            lv = float(m.group(1).replace(',', '.'))
            if lv in (10, 30, 100, 300, 500):
                a['leak'] = int(lv)
    if 'ip' not in a:
        m = _IP_RE.search(name)
        if m:
            a['ip'] = 'IP' + m.group(1)
    if cat == 'enc' and ('h' not in a or 'w' not in a or 'd' not in a):
        m = _DIM3_RE.search(name)
        if m:
            a.setdefault('h', m.group(1))
            a.setdefault('w', m.group(2))
            a.setdefault('d', m.group(3))
    if cat == 'km' and 'coil' not in a:
        m = _COIL_RE.search(name)
        if m:
            vol = m.group(1) or m.group(4)
            kind = (m.group(2) or m.group(3) or '').upper().replace('/', '').replace('АС', 'AC').replace('ДС', 'DC')
            a['coil'] = f'{vol}В {kind}'
    if cat == 'relay' and 'rmin' not in a:
        m = _RANGE_RE.search(name)
        if m:
            r1, r2 = float(m.group(1).replace(',', '.')), float(m.group(2).replace(',', '.'))
            if 0.05 <= r1 < r2 <= 2000:
                a['rmin'] = int(r1) if r1.is_integer() else r1
                a['rmax'] = int(r2) if r2.is_integer() else r2
    if cat == 'enc' and 'mod' not in a:
        m = _MOD_RE.search(name)
        if not m:
            m = re.search(r'(?:щр[нв]|кмп[нв]|щур[нв])[-\s]*(?:[пp][-\s]*)?(?:\d\/)?(\d{1,3})(?!\d)', name, re.I)
        if m:
            mv = int(m.group(1))
            if 2 <= mv <= 300:
                a['mod'] = mv
    return a


def main():
    raw_zip = _download_zip()
    cards = _load_cards()

    with zipfile.ZipFile(io.BytesIO(raw_zip)) as outer:
        xnames = [n for n in outer.namelist() if n.lower().endswith('.xlsx')]
        if not xnames:
            raise RuntimeError(f'В архиве IEK нет .xlsx: {outer.namelist()}')
        xname = xnames[0]
        print(f'Файл прайса внутри архива: {xname}')
        xbytes = outer.read(xname)

    items = []
    seen = set()
    skipped_brand = Counter()
    cats = Counter()
    with_rrc = 0
    with_base = 0
    with_card_url = 0
    no_price = 0

    with zipfile.ZipFile(io.BytesIO(xbytes)) as xz:
        ss = []
        with xz.open('xl/sharedStrings.xml') as f:
            for _, el in ET.iterparse(f, events=('end',)):
                if el.tag.endswith('}si'):
                    ss.append(''.join(t.text or '' for t in el.iter() if t.tag.endswith('}t')))
                    el.clear()
        print(f'sharedStrings: {len(ss):,}')

        with xz.open('xl/worksheets/sheet1.xml') as f:
            for _, el in ET.iterparse(f, events=('end',)):
                if not el.tag.endswith('}row'):
                    continue
                rnum = int(el.attrib.get('r', 0))
                if rnum < 8:
                    el.clear()
                    continue
                cols = {}
                for c in el:
                    ref = c.attrib.get('r', '')
                    i = 0
                    while i < len(ref) and ref[i].isalpha():
                        i += 1
                    col = ref[:i]
                    if col not in ('A', 'B', 'E', 'H', 'M'):
                        continue
                    t = c.attrib.get('t', '')
                    v_el = next((ch for ch in c if ch.tag.endswith('}v')), None)
                    if v_el is None or v_el.text is None:
                        continue
                    if t == 's':
                        idx = int(v_el.text)
                        val = ss[idx] if 0 <= idx < len(ss) else ''
                    elif t == 'inlineStr':
                        val = ''.join(x.text or '' for x in c.iter() if x.tag.endswith('}t'))
                    else:
                        val = v_el.text
                    cols[col] = val
                el.clear()

                sku = (cols.get('A') or '').strip()
                name = (cols.get('B') or '').strip()
                if not sku or not name:
                    continue
                m_skip = _SKIP_BRANDS_RE.search(name)
                if m_skip:
                    skipped_brand[m_skip.group(1).upper()] += 1
                    continue

                ns = _norm_sku(sku)
                if ns in seen:
                    continue
                seen.add(ns)

                rrc = _price(cols.get('M'))
                base = _price(cols.get('H'))
                if rrc is not None:
                    p = rrc
                    with_rrc += 1
                elif base is not None:
                    p = base
                    with_base += 1
                else:
                    p = None
                    no_price += 1

                zak = (cols.get('E') or '').strip()
                st = 'Заказная' if zak.lower().startswith('заказ') else None
                if p is None and not st:
                    st = 'Цена по запросу'

                card = cards.get(ns)
                card_url = card.get('url') if card else None
                if card_url:
                    with_card_url += 1
                url = card_url or f'https://qr.iek.group/{urllib.parse.quote(sku, safe="-_./")}'
                cat = _classify(sku, name, card_url=card_url)
                cats[cat] += 1
                base_a = _card_attrs(card) if card else {}
                attrs = _extract_attrs(name, cat, base_a)

                rec = {'s': sku[:120], 'n': name, 'c': cat, 'a': attrs}
                if p is not None:
                    rec['p'] = p
                if st:
                    rec['st'] = st
                if card_url:
                    rec['u'] = card_url
                items.append(rec)

    # Добавляем карточки из cards.jsonl, которых вдруг нет в прайсе
    added_cards_only = 0
    for ns, card in cards.items():
        if ns in seen:
            continue
        sku = (card.get('article') or '').strip()
        name = (card.get('name') or '').strip()
        if not sku or not name:
            continue
        if _SKIP_BRANDS_RE.search(name):
            continue
        seen.add(ns)
        card_url = card.get('url')
        cat = _classify(sku, name, card_url=card_url)
        attrs = _extract_attrs(name, cat, _card_attrs(card))
        rec = {'s': sku[:120], 'n': name, 'c': cat, 'a': attrs, 'st': 'Цена по запросу'}
        if card_url:
            rec['u'] = card_url
        items.append(rec)
        cats[cat] += 1
        added_cards_only += 1

    with gzip.open(OUT_PATH, 'wt', encoding='utf-8', compresslevel=9) as out:
        json.dump({'source': 'iek.ru/products/price', 'items': items}, out, ensure_ascii=False, separators=(',', ':'))

    sz = os.path.getsize(OUT_PATH)
    print(f'Сохранено {OUT_PATH}: {sz:,} байт ({len(items):,} позиций)')
    print(f'Цены: РРЦ={with_rrc:,}, базовая={with_base:,}, без цены={no_price:,}; с прямым URL cards.jsonl={with_card_url:,}; только из cards={added_cards_only:,}')
    print('Пропущено брендов:', dict(skipped_brand))
    print('По категориям:', dict(cats.most_common()))


if __name__ == '__main__':
    main()

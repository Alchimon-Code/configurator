"""Раскладка позиций по конфигураторам типов изделий (реле, автоматы, УЗО, контакторы).

Позиции из смешанных или «прочих» разделов переносятся в общие разделы типа изделия по названию:
реле → relay, контакторы → km, модульные автоматы → mcb, литые → mccb, АВДТ → avdt, УЗО → uzo.
Позиции из специализированных разделов (k_rel, sh_rel, k_power, mcb и т. д.) не трогаются.
Для перенесённых реле и автоматов, у которых нет характеристик в карточке, параметры берутся из названия.
"""
import re

# разделы-источники, из которых переносятся позиции
SRC_RELAY = {'k_ctrl', 'k_din', 'k_other', 'k_nosec', 'e_other', 'i_auto', 'i_other', 'sd_ctrl', 'sd_other', 'i_switch', 'i_modul'}
SRC_KM = {'k_din', 'k_ctrl', 'k_other', 'k_nosec', 'e_other', 'sd_ctrl', 'sd_other', 'i_switch', 'i_modul'}
SRC_AUTO = {'k_other', 'k_nosec', 'e_other', 'i_other', 'sd_other', 'k_ctrl'}

RELAY_RE = re.compile(r'^(Реле|Программируемое реле|ТЕПЛОВОЕ РЕЛЕ|Тепловое реле|Реле электротепл)', re.I)
KM_RE = re.compile(r'^(Контактор|Мини-контактор|Пускатель)', re.I)
AVDT_RE = re.compile(r'АВДТ|\bDVA\b|\bAVDT\b|дифавтомат', re.I)
UZO_RE = re.compile(r'^(УЗО|ВДТ|Устройство защитного отключения|Выключатель дифференциальн)', re.I)
AUTO_RE = re.compile(r'^(Выключатель автоматический|Автоматический выключатель|Автомат\b|ВА ?\d{2}\b)', re.I)
MCCB_RE = re.compile(r'OptiMat|в литом|ВА ?5\d|ВА ?88|ВА ?6\d', re.I)

_CO = re.compile(r'(\d)\s?CO\b', re.I)
_CUR = re.compile(r'\b(\d+(?:[.,]\d+)?)\s?A\b')
_COIL = re.compile(r'\b(\d+(?:[-–]\d+)?)\s?(VAC|VDC|V|В)\b(?:\s?(AC|DC))?', re.I)


# новые общие разделы для позиций из «прочих» разделов брендов: (id, название)
CATS_EXTRA = [
    ('meas', 'Измерительные приборы и трансформаторы'),
    ('psu', 'Источники питания, ИБП и преобразователи'),
    ('surge', 'Защита от перенапряжений (УЗИП)'),
    ('swacc', 'Аксессуары автоматов и контакторов'),
    ('enc', 'Корпуса, панели и комплектующие шкафов'),
]

OTHER_SRC = {'k_other', 'k_nosec', 'e_other', 'i_other', 'sd_other', 'dk_lv', 'dk_other'}
# порядок важен: первое совпадение побеждает
OTHER_RULES = [
    (re.compile(r'^Светильник', re.I), 'i_light'),
    (re.compile(r'^(Трансформатор (тока|напряжения)|Измерительный трансформатор|Амперметр|Вольтметр|Мультиметр|Счетчик|Счётчик|Ваттметр|Частотомер|Измеритель)', re.I), 'meas'),
    (re.compile(r'^(Источник бесперебойного|Импульсный источник|Косинусный|Преобразователь частоты|Антирезонансный дроссель|Блок питания|Источник питания)', re.I), 'psu'),
    (re.compile(r'^(УЗИП|ОПН|Ограничитель перенапряжений)', re.I), 'surge'),
    (re.compile(r'^(Контакт дополнительный|Контакт доп\.|Расц\. незав|Расцепитель|Блокировка|Блок замены)', re.I), 'swacc'),
    (re.compile(r'^(Корпус|Панель|Дверь|Шина нулевая|Шины выносные|Каркас|Крыша|Ограждение|Пластрон|Ящик|Щит|Комплект внутренний|Комплект внешних|Комплект универсальный|Разделитель|Плата монтажная|Стойка|Комплект корпуса|Комплект шкафа|Монтажная панель|Перегородк|Коробка распаячная)', re.I), 'enc'),
    (re.compile(r'^(Наконечник|Клемма|Соединитель|Труба гофр|Хомут|Кабель|Мачта|Молниеприем|Гильза|Изолятор)', re.I), 'i_mount'),
]


def other_target(name):
    for rx, t in OTHER_RULES:
        if rx.search(name):
            return t
    return None


def _from_name(name, a):
    """Параметры реле из названия, если их нет в карточке."""
    if 'cnt' not in a:
        m = _CO.search(name)
        if m:
            a['cnt'] = f'{m.group(1)}CO'
    if 'cur' not in a:
        m = _CUR.search(name)
        if m:
            a['cur'] = float(m.group(1).replace(',', '.'))
    if 'coil' not in a:
        m = _COIL.search(name)
        if m:
            rod = (m.group(3) or ('AC' if 'AC' in m.group(2).upper() else 'DC' if 'DC' in m.group(2).upper() else ''))
            a['coil'] = f"{m.group(1).replace('-', '–')} В" + (f' {rod}' if rod else '')
    return a


def target(cat, name):
    """Раздел назначения или None, если позицию не переносим."""
    if cat in OTHER_SRC:
        t = other_target(name)
        if t:
            return t
    if RELAY_RE.match(name) and cat in SRC_RELAY:
        return 'relay'
    if KM_RE.match(name) and cat in SRC_KM:
        return 'km'
    if cat in SRC_AUTO:
        if UZO_RE.match(name):
            return 'uzo'
        if AUTO_RE.match(name) or AVDT_RE.search(name):
            if AVDT_RE.search(name):
                return 'avdt'
            return 'mccb' if MCCB_RE.search(name) else 'mcb'
    return None


def route(items):
    """Переносит позиции в разделы типов изделий. Возвращает счётчик переносов по разделам."""
    moved = {}
    for it in items:
        c = it.get('c')
        t = target(c, it.get('n') or '')
        if not t:
            continue
        it['c'] = t
        if t == 'relay':
            it['a'] = _from_name(it.get('n') or '', dict(it.get('a') or {}))
        moved[t] = moved.get(t, 0) + 1
    return moved

"""Загружает официальный каталог российских кабелей Паритет (https://paritet.su/sitemap.xml)
— КДВВГ/КДВЭВГ, КСВВ/КСВЭВ, КСПВ/КСПЭВ, КИС-В/КИС-П, Броня КИС, КВК, ПМПнг(А)-HF, ParLan, ШВЭВ.

Сохраняет sources/brands/paritet/paritet_catalog.json.gz (только stdlib).
"""
import gzip
import json
import os
import re
import urllib.request
from collections import Counter

DIR = os.path.dirname(os.path.abspath(__file__))
OUT_PATH = os.path.join(DIR, 'paritet_catalog.json.gz')
SITEMAP = 'https://paritet.su/sitemap.xml'

FAMILY_MAP = {
    'kdvvg_kdvevg': ('КДВВГ / КДВЭВГ', 'Кабель контрольный', 'ПВХ'),
    'ksvv_ksvev': ('КСВВ / КСВЭВ', 'Кабель сигнализации', 'ПВХ'),
    'kspv_kspev': ('КСПВ / КСПЭВ', 'Кабель сигнализации', 'ПЭ'),
    'kvk_p': ('КВК-П', 'Кабель комбинированный (уличный)', 'ПЭ'),
    'kvk_v': ('КВК-В', 'Кабель комбинированный', 'ПВХ'),
    'nvm': ('НВМ', 'Провод монтажный', 'ПВХ'),
    'kis_v': ('КИС-В', 'Кабель RS-485 / Modbus', 'ПВХ'),
    'kis_p': ('КИС-П', 'Кабель RS-485 / Modbus (уличный)', 'ПЭ'),
    'kis_mr_ung_s': ('КИС-МР-нг(А)-LS', 'Кабель RS-485 огнестойкий', 'нг(А)-LS'),
    'kis_mr_v': ('КИС-МР-В', 'Кабель RS-485', 'ПВХ'),
    'bronya_4': ('Броня', 'Кабель бронированный', 'Броня'),
    'bronya_5': ('Броня', 'Кабель бронированный', 'Броня'),
    'bronya_kis_vk': ('Броня КИС-ВК', 'Кабель RS-485 бронированный', 'Броня'),
    'bronya_kis_pk': ('Броня КИС-ПК', 'Кабель RS-485 бронированный (уличный)', 'Броня'),
    'kksp': ('ККСП', 'Кабель комбинированный', 'ПЭ'),
    'kksv': ('ККСВ', 'Кабель комбинированный', 'ПВХ'),
    'pmpng_a_hf': ('ПМПнг(А)-HF', 'Кабель монтажный безгалогеновый', 'нг(А)-HF'),
    'pmpeng_a_hf': ('ПМПЭнг(А)-HF', 'Кабель монтажный экранированный HF', 'нг(А)-HF'),
    'shvev': ('ШВЭВ', 'Шнур экранированный', 'ПВХ'),
    'shvep': ('ШВЭП', 'Шнур экранированный уличный', 'ПЭ'),
    'parlan': ('ParLan', 'Кабель витая пара Ethernet', 'ПВХ/LSZH'),
    'kpsng_a_frls': ('КПСнг(А)-FRLS', 'Кабель пожарный огнестойкий', 'нг(А)-FRLS'),
    'kpseng_a_frls': ('КПСЭнг(А)-FRLS', 'Кабель пожарный экранированный', 'нг(А)-FRLS'),
    'kpsng_a_frhf': ('КПСнг(А)-FRHF', 'Кабель пожарный безгалогеновый', 'нг(А)-FRHF'),
}

_TR_WORDS = [
    ('kdvevg', 'КДВЭВГ'), ('kdvvg', 'КДВВГ'), ('ksvev', 'КСВЭВ'), ('ksvv', 'КСВВ'),
    ('kspev', 'КСПЭВ'), ('kspv', 'КСПВ'), ('kpseng', 'КПСЭнг'), ('kpsng', 'КПСнг'),
    ('pmpeng', 'ПМПЭнг'), ('pmpng', 'ПМПнг'), ('kis_mr', 'КИС-МР'), ('kis_vk', 'КИС-ВК'),
    ('kis_pk', 'КИС-ПК'), ('kis_v', 'КИС-В'), ('kis_p', 'КИС-П'), ('kvk_p', 'КВК-П'),
    ('kvk_v', 'КВК-В'), ('shvev', 'ШВЭВ'), ('shvep', 'ШВЭП'), ('parlan', 'ParLan'),
    ('kksp', 'ККСП'), ('kksv', 'ККСВ'), ('nvm', 'НВМ'), ('frls', 'FRLS'), ('frhf', 'FRHF'),
    ('ung_s', 'нг(А)-LS'), ('ng_a_hf', 'нг(А)-HF'), ('ng_a_ls', 'нг(А)-LS'),
    ('ng_a_frls', 'нг(А)-FRLS'), ('ng_a_frhf', 'нг(А)-FRHF'), ('lszh', 'LSZH'),
]


def _decode_slug(slug, fam_key):
    s = slug.lower().strip('/')
    # Число жил × сечение: например 2kh0_97_mm или 1kh2kh0_64_mm или 4kh1_5
    m_pair = re.search(r'(\d+)kh(\d+)kh(\d+(?:_\d+)?)', s)
    m_one = re.search(r'(\d+)kh(\d+(?:_\d+)?)', s)
    cores = None
    cs = None
    dim_txt = ''
    if m_pair:
        p1, p2, s_cs = int(m_pair.group(1)), int(m_pair.group(2)), float(m_pair.group(3).replace('_', '.'))
        cores = p1 * p2
        cs = int(s_cs) if s_cs.is_integer() else s_cs
        dim_txt = f'{p1}×{p2}×{cs}'.replace('.', ',')
    elif m_one:
        cores = int(m_one.group(1))
        s_cs = float(m_one.group(2).replace('_', '.'))
        cs = int(s_cs) if s_cs.is_integer() else s_cs
        dim_txt = f'{cores}×{cs}'.replace('.', ',')

    label = s
    for k, v in _TR_WORDS:
        label = label.replace(k, v)
    label = re.sub(r'(\d+)kh(\d+)kh(\d+(?:_\d+)?)', lambda m: f"{m.group(1)}×{m.group(2)}×{m.group(3).replace('_', ',')}", label)
    label = re.sub(r'(\d+)kh(\d+(?:_\d+)?)', lambda m: f"{m.group(1)}×{m.group(2).replace('_', ',')}", label)
    label = label.replace('_mm', ' мм').replace('_', ' ').strip()
    label = re.sub(r'\s+', ' ', label)
    if fam_key == 'parlan':
        label = label.replace('parlan', 'ParLan')
    fam_info = FAMILY_MAP.get(fam_key)
    ser = fam_info[0] if fam_info else fam_key.upper()
    kind = fam_info[1] if fam_info else 'Кабель'
    fire = 'нг(А)-FRLS' if 'frls' in s else ('нг(А)-FRHF' if 'frhf' in s else ('нг(А)-HF' if 'hf' in s else ('нг(А)-LS' if ('ls' in s or 'ung_s' in s) else ('LSZH' if 'lszh' in s else 'Обычное'))))
    shield = 'Э' in ser or 'ev' in s or 'e_' in s or 'eng' in s
    armored = 'bronya' in fam_key or 'bronya' in s
    # Красивое имя
    pretty = f'{kind} {label[0].upper() + label[1:]} Паритет' if label else f'{kind} {ser} Паритет'
    a = {'series': ser, 'material': 'Медь', 'fire': fire}
    if cores is not None and 1 <= cores <= 100:
        a['cores'] = cores
    if cs is not None and 0.1 <= cs <= 240:
        a['cs'] = cs
    if shield:
        a['group'] = 'Экранированный'
    if armored:
        a['group'] = 'Бронированный'
    sku_base = slug.upper().replace('_', '-')
    return sku_base[:80], pretty, a, dim_txt


def main():
    req = urllib.request.Request(SITEMAP, headers={'User-Agent': 'Mozilla/5.0'})
    xml = urllib.request.urlopen(req, timeout=20).read().decode('utf-8', errors='replace')
    locs = [x for x in re.findall(r'<loc>(.*?)</loc>', xml) if '/catalog/' in x and x.count('/') >= 5]
    items = []
    seen = set()
    fams = Counter()
    for url in locs:
        tail = url.split('/catalog/', 1)[1].strip('/')
        parts = tail.split('/')
        if len(parts) < 2:
            continue
        fam_key, slug = parts[0], parts[-1]
        if not slug or slug in ('index', 'catalog'):
            continue
        sku, name, attrs, _ = _decode_slug(slug, fam_key)
        if sku in seen:
            sku = f'{fam_key.upper()[:6]}-{sku}'[:80]
        if sku in seen:
            continue
        seen.add(sku)
        items.append({'s': sku, 'n': name, 'u': url, 'a': attrs})
        fams[fam_key] += 1

    with gzip.open(OUT_PATH, 'wt', encoding='utf-8', compresslevel=9) as f:
        json.dump({'source': 'paritet.su/sitemap.xml', 'items': items}, f, ensure_ascii=False, separators=(',', ':'))
    print(f'Сохранено {OUT_PATH}: {os.path.getsize(OUT_PATH):,} байт ({len(items)} поз.)')
    print('Топ разделов:', fams.most_common(12))


if __name__ == '__main__':
    main()

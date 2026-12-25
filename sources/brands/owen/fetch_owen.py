# -*- coding: utf-8 -*-
"""Загрузка официальных прайсов ОВЕН и MEYERTEC + привязка ссылок и спецификаций ПЛК/МВ/МУ/ПР с owen.ru.

Использует только стандартную библиотеку Python (urllib, zipfile, xml.etree.ElementTree, gzip, json).
Выходные файлы:
  - sources/brands/owen/owen_catalog.json.gz  — полный каталог [art, wname, mod, fname, price_vat, status_code, group, slug]
  - sources/brands/owen/owen_plc_raw.json     — сырые строки ПЛК/СПК/ПР/ПРМ/Мх210/Мх110/HMI/БП/ПМ210 + таблицы /price с owen.ru
"""
import collections
import concurrent.futures
import gzip
import html as htmllib
import io
import json
import os
import re
import sys
import urllib.error
import urllib.request
import xml.etree.ElementTree as ET
import zipfile

OUT_DIR = os.path.dirname(os.path.abspath(__file__))
URL_OWEN_XLSX = 'https://owen.ru/downloads/price_owen.xlsx'
URL_MEYER_XLSX = 'https://owen.ru/downloads/price-list-meyertec.xlsx'
UA = {'User-Agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/131.0 Safari/537.36'}

SKIP_GROUPS = {'Рекламная продукция', 'Сувенирная продукция', 'Товары для перепродажи'}

# Базовая карта проверенных страниц owen.ru для ключевых линеек (резерв и точная привязка).
SEED_SLUGS = {
    'ПЛК210': 'plk210',
    'ПЛК200': 'plk200',
    'ПЛК110': 'plk110_m02',
    'ПЛК110-ТЛ': 'plk110_m02',
    'ПЛК160': 'plk160_m02',
    'СПК107': 'spk1xx',
    'СПК110': 'spk1xx',
    'СПК210-07': 'spk210',
    'СПК210-10': 'spk210',
    'СПК210-15': 'spk210',
    'ПР100': 'pr100',
    'ПР102': 'pr102',
    'ПР103': 'pr103',
    'ПР200': 'pr200',
    'ПР205': 'pr205',
    'ПР225': 'pr225',
    'ПРМ-1': 'prm',
    'ПРМ-2': 'prm',
    'ПРМ-3': 'prm',
    'ПРМ-4': 'prm',
    'ПРМ-5': 'prm',
    'ПРМ-6': 'prm',
    'ПР-ИП485': 'pr_ip485',
    'МВ210-101': 'mv210_101',
    'МВ210-102': 'mv210_102',
    'МВ210-202': 'mv210_202',
    'МВ210-204': 'mv210_204',
    'МВ210-212': 'mv210_212',
    'МВ210-214': 'mv210_214',
    'МВ210-221': 'mv210_221',
    'МУ210-401': 'mu210_401',
    'МУ210-402': 'mu210_402',
    'МУ210-403': 'mu210_403',
    'МУ210-412': 'mu210_412',
    'МУ210-501': 'mu210_501',
    'МУ210-502': 'mu210_502',
    'МК210-301': 'mk210_301',
    'МК210-302': 'mk210_302',
    'МК210-311': 'mk210_311',
    'МК210-312': 'mk210_312',
    'МЭ210-701': 'me210_701',
    'МВ110-16Д': 'mv110_16d_dn',
    'МВ110-16ДН': 'mv110_16d_dn',
    'МВ110-32ДН': 'mv110_32dn',
    'МВ110-8ДФ': 'mv110_8df',
    'МВ110-8А': 'mv110_8a',
    'МВ110-8АС': 'mv110_8as',
    'МВ110-2А': 'mv110_2a',
    'МВ110-1ТД': 'mv110_1td',
    'МВ110-4ТД': 'mv110_4td',
    'МУ110-8Р': 'mu110_8r_8k_8i',
    'МУ110-8К': 'mu110_8r_8k_8i',
    'МУ110-8И': 'mu110_8r_8k_8i',
    'МУ110-16Р': 'mu110_16r_16k',
    'МУ110-16К': 'mu110_16r_16k',
    'МУ110-32Р': 'mu110_32r',
    'МУ110-6У': 'mu110_6u',
    'МК110-4ДН.4Р': 'mk110_4dn_4r',
    'МК110-4К.4Р': 'mk110_4k_4r',
    'МК110-8Д.4Р': 'mk110_8d_4r',
    'МК110-8ДН.4Р': 'mk110_8d_4r',
    'МЭ110-1М': 'me110_1m',
    'МЭ110-1Н': 'me110_1n',
    'МЭ110-1Т': 'me110_1t',
    'МЭ110-3М': 'me110_3m',
    'СП307': 'sp3xx',
    'СП310': 'sp3xx',
    'СП315': 'sp3xx',
    'ВП110': 'vp110',
    'ПМ210': 'pm210',
    'ПМ01': 'pm01',
    'МКОН': 'mkon',
    'АС3-М': 'as3_m',
    'АС4': 'as4',
    'АС4-М': 'as4_m',
    'АС5': 'as5',
    'АС6': 'as6',
    'БП15Б': 'bp15b',
    'БП30Б': 'bp30b',
    'БП60Б': 'bp60b',
    'БП60К': 'bp60k',
    'БП120К': 'bp120k',
    'БП240К': 'bp240k',
    'ИБП60Б': 'ibp60b',
    'ИБП60К': 'ibp60k',
    'ИБП120К': 'ibp120k',
    'ТРМ1': 'trm1',
    '2ТРМ1': '2trm1',
    '2ТРМ0': '2trm0',
    'ТРМ10': 'trm10',
    'ТРМ12': 'trm12',
    'ТРМ32': 'trm32',
    'ТРМ32М': 'trm32m',
    'ТРМ33': 'trm33',
    'ТРМ136': 'trm136',
    'ТРМ138': 'trm138',
    'ТРМ148': 'trm148',
    'ТРМ151': 'trm151',
    'ТРМ251': 'trm251',
    'ТРМ500': 'trm500',
    'ТРМ501': 'trm501',
    'ТРМ1032': 'trm1032',
    'ТРМ1032М': 'trm1032m',
    'ТРМ1033': 'trm1033',
    'ПЧВ0 [М01]': 'pchv0',
    'ПЧВ1 [M01]': 'pchv1_m01',
    'ПЧВ3 [M01]': 'pchv3_m01',
    'ПЧВ3 IP54 [M01]': 'pchv3_m01',
}

PLC_IO_PREFIXES = (
    'ПЛК', 'СПК', 'ПР1', 'ПР2', 'ПРМ-', 'ПР-ИП',
    'МВ210', 'МУ210', 'МК210', 'МЭ210',
    'МВ110', 'МУ110', 'МК110', 'МЭ110',
    'СП3', 'ВП110', 'ПМ210', 'МКОН',
    'БП15Б', 'БП30Б', 'БП60Б', 'БП60К', 'БП120К', 'БП120Б', 'БП240К', 'БП100К',
    'ИБП60', 'ИБП120', 'АС3-М', 'АС4',
)


def fetch(url, timeout=20):
    req = urllib.request.Request(url, headers=UA)
    return urllib.request.urlopen(req, timeout=timeout).read()


def col_idx(ref):
    n = 0
    for ch in ref:
        if ch.isalpha():
            n = n * 26 + (ord(ch.upper()) - 64)
        else:
            break
    return n - 1


def parse_price(s):
    if not s:
        return None
    s = str(s).strip().replace('\xa0', '').replace(' ', '').replace(',', '.')
    try:
        v = float(s)
    except ValueError:
        return None
    if v <= 0:
        return None
    return int(v) if v.is_integer() else round(v, 2)


def iter_xlsx_rows(raw_bytes):
    zf = zipfile.ZipFile(io.BytesIO(raw_bytes))
    shared = []
    if 'xl/sharedStrings.xml' in zf.namelist():
        for _, elem in ET.iterparse(zf.open('xl/sharedStrings.xml'), events=('end',)):
            if elem.tag.endswith('}si'):
                shared.append(''.join(t.text or '' for t in elem.iter() if t.tag.endswith('}t')))
                elem.clear()
    for _, elem in ET.iterparse(zf.open('xl/worksheets/sheet1.xml'), events=('end',)):
        if not elem.tag.endswith('}row'):
            continue
        rnum = int(elem.attrib.get('r', '0'))
        if rnum < 5:
            elem.clear()
            continue
        vals = {}
        for c in elem:
            ci = col_idx(c.attrib.get('r', 'A1'))
            t = c.attrib.get('t')
            v = None
            for sub in c:
                if sub.tag.endswith('}v'):
                    v = sub.text
                elif sub.tag.endswith('}is'):
                    v = ''.join(x.text or '' for x in sub.iter() if x.tag.endswith('}t'))
            if v is not None:
                vals[ci] = shared[int(v)] if t == 's' else v
        elem.clear()
        if vals:
            yield vals


def norm_key(s):
    return re.sub(r'[^a-zа-яё0-9]+', '', str(s).lower().replace('ё', 'е'))


def status_code(st_raw, is_meyer=False):
    s = (st_raw or '').strip().lower()
    if is_meyer:
        if 'снят' in s or 'архив' in s:
            return 'D'
        if 'производ' in s or 'стандарт' in s:
            return 'S'
        if 'заказ' in s:
            return 'Z'
        return 'S'
    if 'стандарт' in s:
        return 'S'
    if 'снят' in s or 'архив' in s:
        return 'D'
    if 'заказ' in s:
        return 'Z'
    return 'Z'


def crawl_catalog_slugs():
    """Собирает карту название/slug -> url со страниц каталога owen.ru."""
    slug_map = {}
    all_slugs = set()
    try:
        cat_html = fetch('https://owen.ru/catalog', timeout=15).decode('utf-8', 'ignore')
    except Exception as e:
        print(f'[warn] Не удалось загрузить /catalog: {e}')
        return slug_map, all_slugs

    cat_urls = sorted(set(re.findall(r'https://owen\.ru/catalog/[a-z0-9_\-]+|(?<=href=")/catalog/[a-z0-9_\-]+', cat_html)))
    cat_urls = [u if u.startswith('http') else 'https://owen.ru' + u for u in cat_urls]
    print(f'[info] Найдено разделов каталога owen.ru: {len(cat_urls)}')

    def grab_cat(u):
        try:
            h = fetch(u, timeout=12).decode('utf-8', 'ignore')
            pairs = re.findall(r'href="(?:https://owen\.ru)?/product/([a-z0-9_\-]+)"[^>]*>(.*?)</a>', h, re.S | re.I)
            out = []
            for slug, label in pairs:
                txt = re.sub(r'\s+', ' ', htmllib.unescape(re.sub(r'<[^>]+>', ' ', label))).strip()
                out.append((slug, txt))
            return out
        except Exception:
            return []

    with concurrent.futures.ThreadPoolExecutor(max_workers=10) as ex:
        for pairs in ex.map(grab_cat, cat_urls):
            for slug, txt in pairs:
                all_slugs.add(slug)
                if txt and len(txt) < 80:
                    nk = norm_key(txt)
                    if nk and nk not in slug_map:
                        slug_map[nk] = slug
    print(f'[info] Собрано уникальных product slug с owen.ru: {len(all_slugs)}')
    return slug_map, all_slugs


def fetch_price_tables(slugs):
    """Загружает таблицы модификаций /product/<slug>/price для ПЛК/СПК/ПР/Мх."""
    tables = {}

    def grab_price(slug):
        u = f'https://owen.ru/product/{slug}/price'
        try:
            h = fetch(u, timeout=12).decode('utf-8', 'ignore')
            rows = []
            for tr in re.findall(r'<tr[^>]*>(.*?)</tr>', h, re.S):
                tds = [re.sub(r'\s+', ' ', htmllib.unescape(re.sub(r'<[^>]+>', ' ', td))).strip()
                       for td in re.findall(r'<td[^>]*>(.*?)</td>', tr, re.S)]
                if len(tds) >= 2 and any(ch.isdigit() for ch in tds[1]):
                    rows.append([tds[0], tds[1]])
            return slug, rows
        except Exception:
            return slug, []

    with concurrent.futures.ThreadPoolExecutor(max_workers=10) as ex:
        for slug, rows in ex.map(grab_price, sorted(slugs)):
            if rows:
                tables[slug] = rows
    print(f'[info] Получены таблицы модификаций /price для {len(tables)} страниц')
    return tables


def clean_group(g):
    return re.sub(r'\s*\(IZ\)\s*$', '', (g or '').strip()).strip()


def resolve_slug(grp_clean, wname, seed_norm, crawled_norm, all_slugs):
    # 1. Точное совпадение группы с SEED_SLUGS
    if grp_clean in SEED_SLUGS:
        s = SEED_SLUGS[grp_clean]
        if not all_slugs or s in all_slugs:
            return s
    # 2. Точное совпадение нормализованной группы с собранными
    ng = norm_key(grp_clean)
    if ng in seed_norm:
        s = seed_norm[ng]
        if not all_slugs or s in all_slugs:
            return s
    if ng in crawled_norm:
        return crawled_norm[ng]
    # 3. Префикс рабочего имени (например ПЛК210-12-CS -> плк210)
    nw = norm_key(wname)
    for k, s in seed_norm.items():
        if len(k) >= 3 and nw.startswith(k):
            if not all_slugs or s in all_slugs:
                return s
    # 4. Транслит/усечение для серийных датчиков
    base = re.split(r'[\s_\-\.]', grp_clean)[0]
    nb = norm_key(base)
    if nb in crawled_norm:
        return crawled_norm[nb]
    return ''


def main():
    print('[step 1] Скачиваем официальный прайс ОВЕН...')
    owen_raw = fetch(URL_OWEN_XLSX, timeout=45)
    print(f'  price_owen.xlsx: {len(owen_raw):,} байт')

    print('[step 2] Скачиваем официальный прайс MEYERTEC...')
    meyer_raw = fetch(URL_MEYER_XLSX, timeout=30)
    print(f'  price-list-meyertec.xlsx: {len(meyer_raw):,} байт')

    print('[step 3] Собираем ссылки каталога owen.ru...')
    crawled_norm, all_slugs = crawl_catalog_slugs()

    seed_norm = {norm_key(k): v for k, v in SEED_SLUGS.items()}

    # Собираем уникальные slug для загрузки /price (только ПЛК/ПР/Мх/HMI/ПМ/БП)
    price_slugs = {
        v for k, v in SEED_SLUGS.items()
        if any(k.startswith(px) for px in ('ПЛК', 'СПК', 'ПР', 'МВ', 'МУ', 'МК', 'МЭ', 'СП3', 'ВП110', 'ПМ210', 'БП'))
    }
    if all_slugs:
        price_slugs = {s for s in price_slugs if s in all_slugs}
    price_tables = fetch_price_tables(price_slugs)

    print('[step 4] Парсим прайс-листы ОВЕН и MEYERTEC...')
    seen_art = set()
    records = []
    plc_raw = []
    skipped_promo = 0
    dup_meyer = 0

    # ОВЕН
    for vals in iter_xlsx_rows(owen_raw):
        art = (vals.get(1) or '').strip()
        wname = (vals.get(2) or '').strip()
        mod = (vals.get(3) or '').strip()
        fname = (vals.get(4) or '').strip()
        price_vat = parse_price(vals.get(6))
        st_raw = (vals.get(7) or '').strip()
        grp_raw = (vals.get(8) or '').strip()
        grp = clean_group(grp_raw)
        if not art or not (fname or wname):
            continue
        if grp in SKIP_GROUPS:
            skipped_promo += 1
            continue
        if art in seen_art:
            continue
        seen_art.add(art)
        slug = resolve_slug(grp, wname, seed_norm, crawled_norm, all_slugs)
        sc = status_code(st_raw, is_meyer=False)
        rec = [art, wname, mod, fname, price_vat, sc, grp, slug]
        records.append(rec)
        if any(wname.startswith(px) or grp.startswith(px) for px in PLC_IO_PREFIXES):
            plc_raw.append(rec)

    owen_count = len(records)

    # MEYERTEC
    for vals in iter_xlsx_rows(meyer_raw):
        art = (vals.get(1) or '').strip()
        wname = (vals.get(2) or '').strip()
        fname = (vals.get(3) or '').strip()
        price_vat = parse_price(vals.get(5))
        grp_raw = (vals.get(6) or '').strip()
        st_raw = (vals.get(11) or '').strip()
        grp = clean_group(grp_raw)
        if not art or not (fname or wname):
            continue
        if grp in SKIP_GROUPS:
            skipped_promo += 1
            continue
        if art in seen_art:
            dup_meyer += 1
            continue
        seen_art.add(art)
        sc = status_code(st_raw, is_meyer=True)
        # Помечаем группу префиксом MEYERTEC для однозначной классификации
        if 'meyertec' not in grp.lower() and 'mt-' not in grp.lower():
            grp_tagged = 'MEYERTEC · ' + grp
        else:
            grp_tagged = grp
        records.append([art, wname, '', fname, price_vat, sc, grp_tagged, ''])

    meyer_count = len(records) - owen_count
    with_price = sum(1 for r in records if r[4] is not None)
    with_slug = sum(1 for r in records if r[7])

    os.makedirs(OUT_DIR, exist_ok=True)
    cat_path = os.path.join(OUT_DIR, 'owen_catalog.json.gz')
    with gzip.open(cat_path, 'wt', encoding='utf-8', compresslevel=9) as f:
        json.dump({'date': '25.12.2026', 'rows': records}, f, ensure_ascii=False, separators=(',', ':'))

    raw_path = os.path.join(OUT_DIR, 'owen_plc_raw.json')
    with open(raw_path, 'w', encoding='utf-8') as f:
        json.dump({'rows': plc_raw, 'price_tables': price_tables}, f, ensure_ascii=False, indent=1)

    sz_mb = os.path.getsize(cat_path) / 1e6
    print(f'\n[done] ОВЕН: {owen_count:,} | MEYERTEC: {meyer_count:,} (пересечений пропущено: {dup_meyer}) | промо пропущено: {skipped_promo}')
    print(f'       Всего: {len(records):,} | с ценой: {with_price:,} | со ссылкой owen.ru: {with_slug:,}')
    print(f'       PLC/IO/PSU записей: {len(plc_raw):,} | таблиц /price: {len(price_tables)}')
    print(f'       Записано: {cat_path} ({sz_mb:.2f} МБ) и {raw_path}')


if __name__ == '__main__':
    main()

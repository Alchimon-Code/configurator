# -*- coding: utf-8 -*-
"""Формирование проверенной базы Segnetics по официальным страницам https://segnetics.com/ru/."""
import json
import os
import re
import ssl
import urllib.request
from html import unescape

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'modules.json')
CTX = ssl.create_default_context()
UA = {'User-Agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/125.0'}


def fetch(url):
    req = urllib.request.Request(url, headers=UA)
    with urllib.request.urlopen(req, timeout=15, context=CTX) as r:
        return r.read().decode('utf-8', 'replace')


def clean(s):
    return re.sub(r'\s+', ' ', unescape(re.sub(r'<[^>]+>', ' ', s))).strip()


def parse_fmr_table(html, url):
    bc = re.sub(r'<style[^>]*>.*?</style>|<script[^>]*>.*?</script>', '', html, flags=re.S | re.I)
    rows = []
    for tr in re.findall(r'<tr[^>]*>(.*?)</tr>', bc, re.S | re.I):
        cells = [clean(c) for c in re.findall(r'<t[dh][^>]*>(.*?)</t[dh]>', tr, re.S | re.I)]
        if len(cells) >= 7 and re.match(r'^FMR\s*-\s*\d{4}-\d{2}-\d$', cells[0]):
            sku = re.sub(r'\s+', '', cells[0])
            num = lambda s: int(s) if s.isdigit() else 0
            di = num(cells[1])
            d_rel = num(cells[2])
            d_tri = num(cells[3])
            d_opt = num(cells[4])
            ai = num(cells[5])
            ao = num(cells[6])
            evd = num(cells[7]) if len(cells) > 7 else 0
            do = d_rel + d_tri + d_opt
            parts = []
            if di:
                parts.append(f'{di} DI')
            do_parts = []
            if d_rel:
                do_parts.append(f'{d_rel} реле')
            if d_tri:
                do_parts.append(f'{d_tri} симистор')
            if d_opt:
                do_parts.append(f'{d_opt} оптореле')
            if do:
                parts.append(f'{do} DO ({", ".join(do_parts)})')
            if ai:
                parts.append(f'{ai} AI унив.')
            if ao:
                parts.append(f'{ao} AO 0–10 В')
            if evd:
                parts.append(f'{evd} EVD (ЭРВ)')
            a = {'series': 'FMR', 'group': 'Модули I/O FMR', 'bus': 'RS-485 / Modbus RTU', 'pwr': '=24 В'}
            if di:
                a['di'] = di
            if do:
                a['do'] = do
                a['out_t'] = 'Реле' if d_rel and not (d_tri or d_opt) else ('Реле+опт.' if d_rel and d_opt and not d_tri else 'Комбинир.')
            if ai:
                a['ai'] = ai
            if ao:
                a['ao'] = ao
            if evd:
                a['evd'] = evd
            rows.append({
                's': sku, 'c': 'g_plc',
                'n': f'Модуль ввода-вывода Segnetics {sku} ({", ".join(parts)})',
                'u': url, 'a': a,
            })
    return rows


def parse_mrl_table(html, url):
    bc = re.sub(r'<style[^>]*>.*?</style>|<script[^>]*>.*?</script>', '', html, flags=re.S | re.I)
    rows = []
    for tr in re.findall(r'<tr[^>]*>(.*?)</tr>', bc, re.S | re.I):
        cells = [clean(c) for c in re.findall(r'<t[dh][^>]*>(.*?)</t[dh]>', tr, re.S | re.I)]
        if len(cells) >= 7 and re.match(r'^MRL\s*-\s*\d{4}-\d{2}-\d$', cells[0]):
            sku = re.sub(r'\s+', '', cells[0])
            num = lambda s: int(s) if s.isdigit() else 0
            di = num(cells[1])
            d_rel = num(cells[2])
            d_tri = num(cells[3])
            d_opt = num(cells[4])
            ai = num(cells[5])
            ao = num(cells[6])
            do = d_rel + d_tri + d_opt
            parts = []
            if di:
                parts.append(f'{di} DI')
            do_parts = []
            if d_rel:
                do_parts.append(f'{d_rel} реле')
            if d_tri:
                do_parts.append(f'{d_tri} симистор')
            if d_opt:
                do_parts.append(f'{d_opt} оптореле')
            if do:
                parts.append(f'{do} DO ({", ".join(do_parts)})')
            if ai:
                parts.append(f'{ai} AI')
            if ao:
                parts.append(f'{ao} AO')
            a = {'series': 'MRL', 'group': 'Модули I/O MRL', 'bus': 'Ext / шина FMR-MRL', 'pwr': '=24 В'}
            if di:
                a['di'] = di
            if do:
                a['do'] = do
            if ai:
                a['ai'] = ai
            if ao:
                a['ao'] = ao
            rows.append({
                's': sku, 'c': 'g_plc',
                'n': f'Компактный модуль расширения Segnetics {sku} ({", ".join(parts)})',
                'u': url, 'a': a,
            })
    return rows


def parse_mr_table(html, url):
    bc = re.sub(r'<style[^>]*>.*?</style>|<script[^>]*>.*?</script>', '', html, flags=re.S | re.I)
    rows = []
    for tr in re.findall(r'<tr[^>]*>(.*?)</tr>', bc, re.S | re.I):
        cells = [clean(c) for c in re.findall(r'<t[dh][^>]*>(.*?)</t[dh]>', tr, re.S | re.I)]
        if len(cells) >= 5 and re.search(r'MR\s*-\s*\d{4}-\d{2}-\d', cells[0]):
            m = re.search(r'MR\s*-\s*\d{4}-\d{2}-\d', cells[0])
            sku = re.sub(r'\s+', '', m.group(0))
            parts = []
            a = {'series': 'MR', 'group': 'Модули I/O MR (SMH/Pixel)', 'bus': 'MR-Bus', 'pwr': '=24 В'}
            ai_m = re.search(r'\d+', cells[1])
            if ai_m and int(ai_m.group(0)):
                a['ai'] = int(ai_m.group(0))
                parts.append(f'{a["ai"]} AI/DI')
            do_m = re.search(r'(\d+)\s*(реле|симистор\w*)', cells[2], re.I)
            if do_m and int(do_m.group(1)):
                a['do'] = int(do_m.group(1))
                a['out_t'] = 'Реле' if 'реле' in do_m.group(2).lower() else 'Симистор'
                parts.append(f'{a["do"]} DO ({do_m.group(2).lower()})')
            ao_m = re.search(r'(\d+)', cells[4])
            if ao_m and int(ao_m.group(1)):
                a['ao'] = int(ao_m.group(1))
                parts.append(f'{a["ao"]} AO 0–10 В')
            rows.append({
                's': sku, 'c': 'g_plc',
                'n': f'Модуль расширения Segnetics {sku} ({", ".join(parts)})',
                'u': url, 'a': a,
            })
    return rows


CONTROLLERS = [
    {
        's': 'SMH4',
        'c': 'g_plc',
        'n': 'Панельный контроллер Segnetics SMH4 (ОВиК/ИТП, сенсорный экран 4.3", Ethernet, RS-485, SMLogix)',
        'u': 'https://segnetics.com/ru/smh4',
        'a': {'series': 'SMH4', 'group': 'Контроллер ОВиК', 'env': 'SMLogix', 'bus': 'Ethernet / RS-485', 'pwr': '=24 В', 'scr': '4.3"'},
    },
    {
        's': 'SMH5',
        'c': 'g_plc',
        'n': 'Панельный контроллер Segnetics SMH5 (ОВиК/АСУЗ, Linux, Ethernet, RS-485, SMLogix)',
        'u': 'https://segnetics.com/ru/smh5',
        'a': {'series': 'SMH5', 'group': 'Контроллер ОВиК', 'env': 'SMLogix', 'bus': 'Ethernet / RS-485', 'pwr': '=24 В', 'scr': 'Сенсорный'},
    },
    {
        's': 'Pixel2',
        'c': 'g_plc',
        'n': 'Контроллер Segnetics Pixel2 (ОВиК/ИТП, модульный, Ethernet, RS-485, SMLogix)',
        'u': 'https://segnetics.com/ru/pixel2',
        'a': {'series': 'Pixel2', 'group': 'Контроллер ОВиК', 'env': 'SMLogix', 'bus': 'Ethernet / RS-485', 'pwr': '=24 В', 'scr': 'ЖК'},
    },
    {
        's': 'Pixel',
        'c': 'g_plc',
        'n': 'Контроллер Segnetics Pixel (ОВиК/ИТП, компактный, RS-485, SMLogix)',
        'u': 'https://segnetics.com/ru/pixel',
        'a': {'series': 'Pixel', 'group': 'Контроллер ОВиК', 'env': 'SMLogix', 'bus': 'RS-485', 'pwr': '=24 В', 'scr': 'ЖК'},
    },
    {
        's': 'Matrix',
        'c': 'g_plc',
        'n': 'Высокопроизводительный контроллер диспетчеризации Segnetics Matrix (MTBus, Ethernet, RS-485)',
        'u': 'https://segnetics.com/ru/mtx',
        'a': {'series': 'Matrix', 'group': 'Контроллер диспетчеризации', 'env': 'SMLogix / SMArt', 'bus': 'Ethernet / RS-485 / MTBus', 'pwr': '=24 В'},
    },
    {
        's': 'SMH2010',
        'c': 'g_plc',
        'n': 'Панельный контроллер Segnetics SMH2010 (ОВиК, ЖК, RS-485, SMLogix)',
        'u': 'https://segnetics.com/ru/smh2010',
        'a': {'series': 'SMH2010', 'group': 'Контроллер ОВиК', 'env': 'SMLogix', 'bus': 'RS-485', 'pwr': '=24 В', 'scr': 'ЖК'},
    },
]


def main():
    modules = list(CONTROLLERS)
    fmr = parse_fmr_table(fetch('https://segnetics.com/ru/fmr'), 'https://segnetics.com/ru/fmr')
    mrl = parse_mrl_table(fetch('https://segnetics.com/ru/mrl'), 'https://segnetics.com/ru/mrl')
    mr = parse_mr_table(fetch('https://segnetics.com/ru/mr'), 'https://segnetics.com/ru/mr')
    modules.extend(fmr)
    modules.extend(mrl)
    modules.extend(mr)
    print(f'Parsed: controllers={len(CONTROLLERS)}, FMR={len(fmr)}, MRL={len(mrl)}, MR={len(mr)}')
    assert len(fmr) >= 12, f'Expected 12 FMR modules, got {len(fmr)}'
    assert len(mrl) >= 15, f'Expected 15 MRL modules, got {len(mrl)}'
    assert len(mr) >= 6, f'Expected 6 MR modules, got {len(mr)}'
    with open(OUT, 'w', encoding='utf-8') as f:
        json.dump({'date': '25.12.2026', 'source': 'https://segnetics.com/ru/', 'modules': modules}, f, ensure_ascii=False, indent=2)
    print(f'Saved {len(modules)} Segnetics items -> {OUT}')


if __name__ == '__main__':
    main()

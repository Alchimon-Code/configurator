"""Скачивает каталоги АКЭЛ (PDF) с ak-el.ru в sources/akel/ и sources/akel/new/.
PDF в репозиторий не кладутся (слишком большие). Запуск: python3 sources/download_pdfs.py
Файл va55pro_12.2026.pdf: адрес на сайте не записан — его нужно скачать вручную и положить в sources/akel/."""
import os, urllib.parse, urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
BASE = 'https://ak-el.ru/upload/pdf/'
# (локальное имя, путь на сайте) — основные каталоги, из которых собирается конфигуратор
MAIN = [
    ('nhl_12.2026.pdf', 'BA47 N-H-L 12.2026-с.pdf'),
    ('aksol_10.2026.pdf', 'BA47_AKSOL_10.2026-с.pdf'),
    ('mcd_07.2026.pdf', 'ВА47 MC-D 07.2026-с.pdf'),
    ('va55pro_07.2026.pdf', None),  # путь: https://ak-el.ru/upload/img/ВА55-PRO_07.2026.pdf
]
# каталоги 2026 г., из которых добавлены позиции ВА57 / MC / аксессуары (sources/akel/new/)
NEW = [
    'BA57_04.2026-с.pdf', 'va57_aksol_2021_10.pdf', 'ВА57_ЭДМ_РМП_ТМ_07.2026.pdf',
    'ВА57-AKSOL НР 11.2025-с.pdf', 'va57_AKSOL_DC_10_2026-с.pdf', 'BA47-MC_11.2026.pdf',
    'BA47-MC-F_07.2026.pdf', 'ВА47_MC-E_07.2026.pdf', 'ВА55_НР-ЭБ_07.2026.pdf',
    'BА55_НР-ТР_02.2026-с.pdf', 'BA55-800VAC_17.09..25.pdf', 'BA47_HBSOL-DC_10.2026.pdf',
    'HBSOL-H _06.2026.pdf', 'BA47_HBSOL-M_07.2026.pdf', 'BA47-MCB-S.pdf',
    'ВА47 MCB-E AKSOL 06.2026.pdf', 'va47_hbsol-s_06-2026.pdf', 'ВА47-BH.pdf',
    'BA47_AKSOL_10.2026-с.pdf',
]


def get(url, out):
    req = urllib.request.Request(url, headers={'User-Agent': 'Mozilla/5.0'})
    data = urllib.request.urlopen(req, timeout=180).read()
    with open(out, 'wb') as f:
        f.write(data)
    print('OK', len(data), out, flush=True)


if __name__ == '__main__':
    akel = os.path.join(HERE, 'akel')
    os.makedirs(os.path.join(akel, 'new'), exist_ok=True)
    for local, site in MAIN:
        if site:
            get(BASE + urllib.parse.quote(site), os.path.join(akel, local))
        else:
            get('https://ak-el.ru/upload/img/' + urllib.parse.quote('ВА55-PRO_07.2026.pdf'), os.path.join(akel, local))
    for name in NEW:
        local = name.replace(' ', '_')
        try:
            get(BASE + urllib.parse.quote(name), os.path.join(akel, 'new', local))
        except Exception as e:  # noqa: BLE001
            print('ERR', name, e, flush=True)

"""Недостающие выключатели из каталогов:
- ВА57_ЭДМ_РМП_ТМ_07.2026.pdf: 4 выключателя (321176, 321201, 321216, 321300) — полные наименования из таблицы «Артикул / Наименование».
- ВА47-BH.pdf: 6 выключателей нагрузки ВН/ВНР (803801–803811); полюсность по суффиксу «(4P)» в наименовании, остальные 3P.
Аксессуары (325105 КПВК, 211113–211129 КВН/КАС/КСС/ККС, 209160–209162, 200300) сюда не входят.
Вывод: edm_bh_items.json"""
import json, pathlib, re
HERE = pathlib.Path(__file__).parent
OUT = HERE / 'edm_bh_items.json'
items = [
    dict(c='ba57_edm_x', s='321176', name='ВА57-AKSOL690V-80-203ТМ100-СТ', frame=250, trip='ТМ', cur=100, icu=80, poles=3, src='ВА57_ЭДМ_РМП_ТМ_07.2026', pg=None),
    dict(c='ba57_edm_x', s='321201', name='ВА57-AKSOL690V-80-203ТММ40-СТ', frame=250, trip='ТММ', cur=40, icu=80, poles=3, src='ВА57_ЭДМ_РМП_ТМ_07.2026', pg=None),
    dict(c='ba57_edm_x', s='321216', name='ВА57-AKSOL690V-80-603ТММ630-СТ', frame=630, trip='ТММ', cur=630, icu=80, poles=3, src='ВА57_ЭДМ_РМП_ТМ_07.2026', pg=None),
    dict(c='ba57_edm_x', s='321300', name='ВА57-AKSOL690V-55-203ТММ32-СТ', frame=250, trip='ТММ', cur=32, icu=55, poles=3, src='ВА57_ЭДМ_РМП_ТМ_07.2026', pg=None),
    dict(c='ba47_bh', s='803801', name='ВА47 ВН-63А-С', poles=3, cur=63, src='ВА47-BH', pg=None),
    dict(c='ba47_bh', s='803803', name='ВА47 ВН-100А-С', poles=3, cur=100, src='ВА47-BH', pg=None),
    dict(c='ba47_bh', s='803806', name='ВА47 ВН-100А-С(4P)', poles=4, cur=100, src='ВА47-BH', pg=None),
    dict(c='ba47_bh', s='803808', name='ВА47 ВНР-63А-С', poles=3, cur=63, src='ВА47-BH', pg=None),
    dict(c='ba47_bh', s='803809', name='ВА47 ВНР-100А-С', poles=3, cur=100, src='ВА47-BH', pg=None),
    dict(c='ba47_bh', s='803811', name='ВА47 ВНР-100А-С(4P)', poles=4, cur=100, src='ВА47-BH', pg=None),
]
# страницы: номер страницы PDF, где найден артикул (поиск по текстовому слою)
def find_pages():
    NEW = HERE / 'new'
    for it in items:
        f = NEW / ('ВА57_ЭДМ_РМП_ТМ_07.2026.txt' if it['src'].startswith('ВА57') else 'ВА47-BH.txt')
        pages = re.split(r'=== PAGE (\d+) ===', f.read_text(encoding='utf-8', errors='replace'))
        cur = 0
        for k in range(1, len(pages), 2):
            if re.search(r'(?<!\d)' + it['s'] + r'(?!\d)', pages[k + 1]):
                cur = int(pages[k]); break
        it['pg'] = cur
for it in items:
    if it['c'] == 'ba57_edm_x' and it['s'] == '321300':
        pass
find_pages()
json.dump({'items': items}, open(OUT, 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
print('items', len(items), [(i['s'], i['pg']) for i in items])

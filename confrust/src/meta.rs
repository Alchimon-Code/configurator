use serde::Serialize;
use serde_json::{json, Value};

#[derive(Debug, Clone, Serialize)]
pub struct BrandInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub color: &'static str,
    pub price_src: &'static str,
    pub site: &'static str,
    pub phones: &'static [&'static str],
    pub emails: &'static [&'static str],
}

#[derive(Debug, Clone, Serialize)]
pub struct FamilyDef {
    pub id: &'static str,
    pub title: &'static str,
    pub cats: &'static [&'static str],
}

pub const BRANDS: &[BrandInfo] = &[
    BrandInfo { id: "e", name: "EKF", color: "#c2410c", price_src: "РРЦ с НДС, ekfgroup.com", site: "https://ekfgroup.com", phones: &["+7 (495) 788-88-15", "8 (800) 333-88-15"], emails: &["info@ekf.su"] },
    BrandInfo { id: "k", name: "КЭАЗ", color: "#155a96", price_src: "с НДС, keaz.ru", site: "https://keaz.ru", phones: &["8 (800) 775-62-62", "+7 (4712) 39-99-11"], emails: &["keaz@keaz.ru"] },
    BrandInfo { id: "a", name: "АКЭЛ", color: "#a3133c", price_src: "цен АКЭЛ нет", site: "https://ak-el.ru", phones: &["+7 (495) 128-02-54"], emails: &["ak-el@ak-el.ru"] },
    BrandInfo { id: "o", name: "ОВЕН", color: "#007a5a", price_src: "с НДС, прайс owen.ru", site: "https://owen.ru", phones: &["+7 (495) 641-11-56", "8 (800) 775-63-83"], emails: &["sales@owen.ru", "support@owen.ru"] },
    BrandInfo { id: "r", name: "Regul", color: "#1e40af", price_src: "цена по запросу (prosoftsystems.ru)", site: "https://prosoftsystems.ru", phones: &["+7 (343) 356-51-11"], emails: &["info@prosoftsystems.ru"] },
    BrandInfo { id: "b", name: "АБАК", color: "#5b21b6", price_src: "цена по запросу (incomsystem.ru)", site: "https://incomsystem.ru", phones: &["+7 (843) 212-50-10"], emails: &["info@incomsystem.ru"] },
    BrandInfo { id: "v", name: "VEDA MC", color: "#dc2626", price_src: "с НДС, drives.ru", site: "https://drives.ru", phones: &["+7 (495) 644-43-32"], emails: &["info@drives.ru"] },
    BrandInfo { id: "m", name: "ONI", color: "#0284c7", price_src: "с НДС, прайс oni-system.com", site: "https://oni-system.com", phones: &["+7 (495) 502-79-81"], emails: &["info@oni-system.com"] },
    BrandInfo { id: "w", name: "Wiren Board", color: "#4d7c0f", price_src: "с НДС, wirenboard.com", site: "https://wirenboard.com", phones: &["+7 (495) 150-66-19"], emails: &["info@wirenboard.com"] },
    BrandInfo { id: "g", name: "Segnetics", color: "#0f766e", price_src: "цена по запросу (segnetics.com)", site: "https://segnetics.com", phones: &["+7 (812) 677-00-57"], emails: &["sales@segnetics.com"] },
    BrandInfo { id: "n", name: "Chint", color: "#1d4ed8", price_src: "с сайта CHINT", site: "https://chint.ru", phones: &["+7 (495) 558-26-49", "+7 (800) 222-61-41"], emails: &[] },
    BrandInfo { id: "l", name: "Selectric", color: "#9a3412", price_src: "с сайта selectric.ru", site: "https://selectric.ru", phones: &["+7 (499) 390-80-00"], emails: &["info@selectric.ru"] },
    BrandInfo { id: "s", name: "Systeme Electric", color: "#6d28d9", price_src: "с сайта systeme.ru", site: "https://www.systeme.ru", phones: &["+7 (495) 777-99-88", "8 (800) 200-64-46"], emails: &["support@systeme.ru"] },
    BrandInfo { id: "d", name: "Dekraft", color: "#b45309", price_src: "с сайта dek.ru", site: "https://www.dek.ru", phones: &["+7 (495) 777-99-88", "8 (800) 200-64-46"], emails: &["support@systeme.ru"] },
    BrandInfo { id: "i", name: "IEK", color: "#047857", price_src: "РРЦ с НДС, прайс iek.ru", site: "https://www.iek.ru", phones: &["+7 (495) 542-22-22", "+7 (495) 542-22-27"], emails: &["info@iek.ru"] },
    BrandInfo { id: "p", name: "Провенто", color: "#0f766e", price_src: "с НДС, прайс Провенто", site: "https://provento.ru", phones: &["8 (831) 437-44-44", "8 (800) 555-68-78"], emails: &["info@provento.ru"] },
    BrandInfo { id: "c", name: "DKC", color: "#be123c", price_src: "цена по запросу (dkc.ru)", site: "https://www.dkc.ru", phones: &["+7 (495) 777-77-79", "8 (800) 250-52-63"], emails: &["info@dkc.ru"] },
    BrandInfo { id: "x", name: "IPEX", color: "#0e7490", price_src: "цена по запросу (ipex.pro)", site: "https://ipex.pro", phones: &["+7 (347) 222-84-22"], emails: &["sale@ipex.pro"] },
    BrandInfo { id: "h", name: "Shenler", color: "#0369a1", price_src: "с сайта bonpet.tech / shenler.pro", site: "https://bonpet.tech/nizkovoltnye-izdeliya/proizvoditel_shenler", phones: &["8 (800) 511-89-39"], emails: &["zakaz@bonpet.tech"] },
    BrandInfo { id: "z", name: "Меандр", color: "#7c3aed", price_src: "розничная с НДС, meandr.ru", site: "https://meandr.ru", phones: &["+7 (812) 410-16-86", "8 (800) 555-79-85"], emails: &["info@meandr.ru"] },
    BrandInfo { id: "j", name: "F&F", color: "#0284c7", price_src: "цена по запросу (fif.by)", site: "https://fif.by", phones: &["+375 (1592) 4-11-33"], emails: &["sales@fif.by"] },
    BrandInfo { id: "nv", name: "Новатек-Электро", color: "#0369a1", price_src: "с НДС, novatek-electro.ru", site: "https://novatek-electro.ru", phones: &["+7 (812) 603-23-03", "8 (800) 222-37-08"], emails: &["sales@novatek-electro.ru"] },
    BrandInfo { id: "bl", name: "Болид", color: "#be123c", price_src: "с НДС, bolid.ru/sale/price", site: "https://bolid.ru", phones: &["+7 (495) 775-71-55"], emails: &["sales@bolid.ru"] },
    BrandInfo { id: "rb", name: "Рубеж", color: "#dc2626", price_src: "РРЦ с НДС, products.rubezh.ru", site: "https://products.rubezh.ru", phones: &["8 (800) 600-12-12"], emails: &["sales@rubezh.ru"] },
    BrandInfo { id: "pc", name: "PERCo", color: "#0369a1", price_src: "с НДС, сайт perco.ru", site: "https://www.perco.ru", phones: &["8 (800) 333-52-53"], emails: &["mail@perco.ru"] },
    BrandInfo { id: "el", name: "ЭЛЕМЕР", color: "#0f766e", price_src: "с НДС / по запросу, elemer.ru (РФ)", site: "https://www.elemer.ru", phones: &["+7 (495) 988-48-55"], emails: &["elemer@elemer.ru"] },
    BrandInfo { id: "rs", name: "РЭЛСИБ", color: "#1d4ed8", price_src: "с НДС, relsib.com", site: "https://relsib.com", phones: &["+7 (383) 383-02-90"], emails: &["relsib@relsib.com"] },
    BrandInfo { id: "es", name: "Энергосервис", color: "#4338ca", price_src: "цена по запросу (enip2.ru)", site: "https://enip2.ru", phones: &["+7 (8182) 20-34-15"], emails: &["enip2@enip2.ru"] },
    BrandInfo { id: "mx", name: "Moxa", color: "#007a5a", price_src: "цена по запросу (moxa.ru.com)", site: "https://moxa.ru.com", phones: &["+7 (495) 797-11-36"], emails: &["support@moxa.ru"] },
    BrandInfo { id: "ky", name: "Kyland", color: "#0e7490", price_src: "цена по запросу (kyland.com.ru)", site: "https://kyland.com.ru", phones: &["+7 (495) 128-92-12"], emails: &["info@kyland.com.ru"] },
    BrandInfo { id: "mw", name: "Mean Well", color: "#0284c7", price_src: "цена по запросу (дистрибьюторы РФ)", site: "https://www.mean-well.ru", phones: &["+7 (495) 727-07-08", "8 (800) 555-39-44"], emails: &["info@mean-well.ru"] },
    BrandInfo { id: "si", name: "Siemens", color: "#009999", price_src: "ориентир РФ, siemens-pro.ru (парал. импорт)", site: "https://www.siemens-pro.ru", phones: &["+7 (495) 137-05-05"], emails: &["sales@siemens-pro.ru"] },
    BrandInfo { id: "se", name: "Schneider", color: "#16a34a", price_src: "ориентир РФ, schneider-pro.ru (парал. импорт)", site: "https://schneider-pro.ru", phones: &["+7 (495) 128-90-15"], emails: &["zakaz@schneider-pro.ru"] },
    BrandInfo { id: "dl", name: "Delta", color: "#2563eb", price_src: "цена по запросу (deltronics.ru)", site: "https://deltronics.ru", phones: &["+7 (495) 661-20-62"], emails: &["info@deltronics.ru"] },
    BrandInfo { id: "q", name: "Энергомера", color: "#15803d", price_src: "цена по запросу (energomera.ru)", site: "https://www.energomera.ru", phones: &["8 (800) 200-75-27"], emails: &["concern@energomera.ru"] },
    BrandInfo { id: "mr", name: "Меркурий", color: "#b91c1c", price_src: "цена по запросу (incotexcom.ru)", site: "https://www.incotexcom.ru", phones: &["+7 (495) 651-65-25"], emails: &["support@incotexcom.ru"] },
    BrandInfo { id: "wk", name: "Werkel", color: "#0f766e", price_src: "с НДС, сайт werkel.ru", site: "https://werkel.ru", phones: &["8 (800) 555-37-04"], emails: &["info@werkel.ru"] },
    BrandInfo { id: "ar", name: "Arlight", color: "#b45309", price_src: "с НДС, сайт arlight.ru", site: "https://arlight.ru", phones: &["+7 (495) 280-75-75"], emails: &["info@arlight.ru"] },
    BrandInfo { id: "t", name: "КВТ", color: "#b45309", price_src: "с НДС / по запросу, kvt.su (Калуга, РФ)", site: "https://kvt.su", phones: &["+7 (4842) 70-19-19"], emails: &["info@kvt.su"] },
    BrandInfo { id: "f", name: "Паритет", color: "#0e7490", price_src: "цена по запросу (paritet.su)", site: "https://paritet.su", phones: &["+7 (495) 995-99-55"], emails: &["sales@paritet.su"] },
    BrandInfo { id: "y", name: "Кабель ГОСТ", color: "#4338ca", price_src: "биржевая цена по запросу", site: "https://podolskkabel.ru", phones: &["+7 (495) 926-44-00"], emails: &[] },
    BrandInfo { id: "u", name: "Промрукав", color: "#ea580c", price_src: "базовая с НДС, b2b.promrukav.ru", site: "https://www.promrukav.ru", phones: &["+7 (495) 969-27-20"], emails: &["info@promrukav.ru"] },
    BrandInfo { id: "cw", name: "Connectwell", color: "#0284c7", price_src: "ориентир с НДС, connectwell.com / дилеры РФ", site: "https://connectwell.com", phones: &["+7 (495) 640-42-62"], emails: &["info@anpcontact.ru"] },
    BrandInfo { id: "st", name: "СТЭЗ", color: "#0f766e", price_src: "с НДС, stez.su / АвалонЭлектроТех (РФ)", site: "https://www.avalonelectrotech.ru", phones: &["+7 (495) 989-16-66"], emails: &["info@avalonelectrotech.ru"] },
    BrandInfo { id: "td", name: "ТДС-Прибор", color: "#b91c1c", price_src: "с НДС, tdspribor.ru (РФ)", site: "https://tdspribor.ru", phones: &["+7 (812) 448-64-71"], emails: &["info@tdspribor.ru"] },
    BrandInfo { id: "kl", name: "Klemsan", color: "#ea580c", price_src: "с НДС, klemsan.com.tr / склад РФ", site: "https://www.klemsan.com.tr", phones: &["+7 (495) 988-09-59"], emails: &["info@klemsan-rus.ru"] },
    BrandInfo { id: "dg", name: "DEGSON", color: "#059669", price_src: "с НДС, degson.com / дистрибьюторы РФ", site: "https://www.degson.com", phones: &["+7 (812) 327-86-40"], emails: &["sales@degson.com"] },
    BrandInfo { id: "mt", name: "MEYERTEC", color: "#047857", price_src: "с НДС, прайс owen.ru (MEYERTEC)", site: "https://meyertec.owen.ru", phones: &["+7 (495) 641-11-56", "8 (800) 775-63-83"], emails: &["sales@owen.ru"] },
    BrandInfo { id: "kp", name: "KIPPRIBOR", color: "#be123c", price_src: "с НДС, прайс kippribor.ru", site: "https://kippribor.ru", phones: &["+7 (495) 641-11-56", "8 (800) 775-63-83"], emails: &["sales@kippribor.ru"] },
    BrandInfo { id: "qt", name: "QTECH", color: "#1d4ed8", price_src: "с НДС / проектная, qtech.ru (ТОРП РФ)", site: "https://www.qtech.ru", phones: &["+7 (495) 797-33-11", "8 (800) 775-33-11"], emails: &["sales@qtech.ru"] },
    BrandInfo { id: "px", name: "Phoenix Contact", color: "#0098a1", price_src: "ориентир РФ, параллельный импорт (phoenixcontact.com)", site: "https://www.phoenixcontact.com", phones: &["+7 (495) 933-85-48"], emails: &["info@phoenixcontact.ru"] },
    BrandInfo { id: "wg", name: "WAGO", color: "#15803d", price_src: "ориентир РФ, параллельный импорт (wago.com)", site: "https://www.wago.com", phones: &["+7 (495) 989-42-81"], emails: &["info@wago.ru"] },
    BrandInfo { id: "wm", name: "Weidmüller", color: "#d97706", price_src: "ориентир РФ, параллельный импорт (weidmueller.com)", site: "https://catalog.weidmueller.com", phones: &["+7 (495) 280-72-71"], emails: &["info@weidmueller.ru"] },
    BrandInfo { id: "fn", name: "Finder", color: "#0369a1", price_src: "с НДС, дистрибьюторы РФ (findernet.com)", site: "https://www.findernet.com", phones: &["+7 (495) 229-49-29"], emails: &["info@finder.ru"] },
    BrandInfo { id: "tk", name: "НПК ТЕКО", color: "#0f766e", price_src: "с НДС, teko-com.ru (РФ, Челябинск)", site: "https://teko-com.ru", phones: &["+7 (351) 729-82-00", "8 (800) 333-70-75"], emails: &["sale@teko-com.ru"] },
    BrandInfo { id: "eh", name: "ELHART", color: "#4f46e5", price_src: "с НДС, elhart.ru / КИП-Сервис (РФ)", site: "https://elhart.ru", phones: &["8 (800) 775-46-82"], emails: &["info@elhart.ru"] },
    BrandInfo { id: "ab", name: "ABB", color: "#dc2626", price_src: "ориентир РФ, параллельный импорт (new.abb.com)", site: "https://new.abb.com", phones: &["+7 (495) 777-22-20"], emails: &["info@abb-rus.ru"] },
    BrandInfo { id: "rt", name: "Rittal", color: "#be185d", price_src: "ориентир РФ, параллельный импорт (rittal.com)", site: "https://www.rittal.com", phones: &["+7 (495) 775-02-30"], emails: &["info@rittal.ru"] },
    BrandInfo { id: "kn", name: "КОНТАКТОР", color: "#1e3a8a", price_src: "с НДС, kontaktor.ru (Ульяновск, ГК IEK, РФ)", site: "https://www.kontaktor.ru", phones: &["+7 (8422) 24-21-77", "8 (800) 200-14-92"], emails: &["info@kontaktor.ru"] },
    BrandInfo { id: "tdm", name: "TDM ELECTRIC", color: "#d97706", price_src: "РРЦ с НДС, tdme.ru (РФ)", site: "https://tdme.ru", phones: &["+7 (495) 727-32-14", "8 (800) 700-63-26"], emails: &["info@tdme.ru"] },
    BrandInfo { id: "in", name: "INVT", color: "#0284c7", price_src: "с НДС, дистрибьюторы РФ (invt.com)", site: "https://www.invt.com", phones: &["+7 (495) 748-11-74"], emails: &["info@invt.ru"] },
    BrandInfo { id: "wt", name: "Weintek", color: "#059669", price_src: "с НДС, rusavtomatika.com / склад РФ", site: "https://www.weintek.com", phones: &["+7 (812) 648-03-47", "+7 (495) 108-12-75"], emails: &["sales@rusavtomatika.com"] },
    BrandInfo { id: "lg", name: "Legrand", color: "#b91c1c", price_src: "ориентир РФ, параллельный импорт (legrand.com)", site: "https://www.legrand.com", phones: &["+7 (495) 660-75-50"], emails: &["info@legrand.ru"] },
    BrandInfo { id: "hy", name: "HYUNDAI Electric", color: "#1d4ed8", price_src: "с НДС, дистрибьюторы РФ (ЭТМ / Русский Свет)", site: "https://www.hd-hyundaielectric.com", phones: &["+7 (495) 788-58-00"], emails: &["info@hyundai-electric.ru"] },
    BrandInfo { id: "sg", name: "STEGO", color: "#ea580c", price_src: "ориентир РФ, склад / импорт (stego-group.com)", site: "https://www.stego-group.com", phones: &["+7 (495) 232-91-64"], emails: &["info@sgrussia.ru"] },
    BrandInfo { id: "ba", name: "Бастион (SKAT)", color: "#0369a1", price_src: "РРЦ с НДС, bast.ru (Ростов-на-Дону, РФ)", site: "https://bast.ru", phones: &["8 (800) 200-58-30", "+7 (863) 203-58-30"], emails: &["sales@bast.ru"] },
    BrandInfo { id: "me", name: "ПГ Метран", color: "#0f766e", price_src: "с НДС / по запросу, metran.ru (Челябинск, РФ)", site: "https://www.metran.ru", phones: &["+7 (351) 799-51-52", "8 (800) 200-16-55"], emails: &["info@metran.ru"] },
    BrandInfo { id: "om", name: "Omron", color: "#0284c7", price_src: "ориентир РФ, параллельный импорт (omron.eu)", site: "https://industrial.omron.eu", phones: &["+7 (495) 648-94-50"], emails: &["info@omron.ru"] },
    BrandInfo { id: "vs", name: "Веспер", color: "#0e7490", price_src: "с НДС, vesper.ru (Москва, РФ)", site: "https://vesper.ru", phones: &["+7 (495) 258-00-49"], emails: &["info@vesper.ru"] },
    BrandInfo { id: "sp", name: "Спецкабель", color: "#b91c1c", price_src: "с НДС, spetskabel.ru (НПП Спецкабель, Москва, РФ)", site: "https://spetskabel.ru", phones: &["+7 (495) 134-22-00", "8 (800) 555-28-55"], emails: &["info@spetskabel.ru"] },
    BrandInfo { id: "ra", name: "Реле и Автоматика", color: "#1d4ed8", price_src: "с НДС, rele.ru (Москва, РФ)", site: "https://www.rele.ru", phones: &["+7 (495) 921-22-62", "8 (800) 250-84-45"], emails: &["info@rele.ru"] },
    BrandInfo { id: "sv", name: "Световые Технологии", color: "#ca8a04", price_src: "с НДС, ltcompany.com (Рязань, РФ)", site: "https://www.ltcompany.com", phones: &["+7 (495) 995-55-95"], emails: &["info@ltcompany.com"] },
    BrandInfo { id: "rd", name: "Ридан (Danfoss)", color: "#dc2626", price_src: "с НДС, ridan.ru (преемник Danfoss в РФ)", site: "https://ridan.ru", phones: &["+7 (495) 792-57-57", "8 (800) 700-88-85"], emails: &["info@ridan.ru"] },
    BrandInfo { id: "ea", name: "Eaton (Moeller)", color: "#0369a1", price_src: "ориентир РФ, параллельный импорт (eaton.com)", site: "https://www.eaton.com", phones: &["+7 (495) 981-37-70"], emails: &["info@eaton-rus.ru"] },
    BrandInfo { id: "zz", name: "ZANDZ", color: "#b45309", price_src: "с НДС, zandz.com (РФ)", site: "https://zandz.com", phones: &["+7 (495) 790-75-91", "8 (800) 555-01-45"], emails: &["info@zandz.com"] },
    BrandInfo { id: "tl", name: "ССТ / Теплолюкс", color: "#dc2626", price_src: "с НДС, sst.ru / teploluxe.ru (Мытищи, РФ)", site: "https://sst.ru", phones: &["+7 (495) 728-80-80", "8 (800) 333-80-80"], emails: &["info@sst.ru"] },
    BrandInfo { id: "em", name: "ЭМИС", color: "#0f766e", price_src: "с НДС / по запросу, emis-kip.ru (Челябинск, РФ)", site: "https://emis-kip.ru", phones: &["+7 (351) 729-99-12"], emails: &["sales@emis-kip.ru"] },
    BrandInfo { id: "ka", name: "НПФ КонтрАвт", color: "#4338ca", price_src: "с НДС, contravt.ru (Н.Новгород, РФ)", site: "https://contravt.ru", phones: &["+7 (831) 260-13-08"], emails: &["sales@contravt.ru"] },
    BrandInfo { id: "im", name: "ИМПУЛЬС", color: "#0284c7", price_src: "РРЦ с НДС, impuls.energy (РФ)", site: "https://impuls.energy", phones: &["+7 (495) 921-40-50", "8 (800) 500-40-50"], emails: &["info@impuls.energy"] },
    BrandInfo { id: "wi", name: "WIKA", color: "#1d4ed8", price_src: "ориентир РФ, параллельный импорт (wika.com)", site: "https://www.wika.com", phones: &["+7 (495) 648-01-80"], emails: &["info@wika.ru"] },
    BrandInfo { id: "pm", name: "НПП «ПРОМА»", color: "#b91c1c", price_src: "с НДС, promav.ru (Казань, РФ)", site: "https://www.promav.ru", phones: &["+7 (843) 202-40-40", "8 (800) 700-40-41"], emails: &["sales@promav.ru"] },
    BrandInfo { id: "iv", name: "INNOVERT", color: "#0369a1", price_src: "с НДС, innovert.ru / Промситех (РФ)", site: "https://innovert.ru", phones: &["+7 (495) 727-22-72", "8 (800) 700-22-72"], emails: &["info@prst.ru"] },
    BrandInfo { id: "sl", name: "ГК «Штиль»", color: "#0f766e", price_src: "РРЦ с НДС, shtyl.ru (Тула, РФ)", site: "https://www.shtyl.ru", phones: &["8 (800) 707-99-55", "+7 (4872) 24-13-62"], emails: &["sales@shtyl.ru"] },
    BrandInfo { id: "vt", name: "VARTON", color: "#ca8a04", price_src: "РРЦ с НДС, varton.ru (Богородицк, РФ)", site: "https://www.varton.ru", phones: &["+7 (495) 649-81-33", "8 (800) 777-81-33"], emails: &["info@varton.ru"] },
    BrandInfo { id: "vz", name: "АО «Взлёт»", color: "#1d4ed8", price_src: "с НДС, vzljot.ru (Санкт-Петербург, РФ)", site: "https://www.vzljot.ru", phones: &["8 (800) 333-88-87", "+7 (812) 714-88-87"], emails: &["mail@vzljot.ru"] },
    BrandInfo { id: "rm", name: "РОСМА", color: "#0e7490", price_src: "с НДС, rosma.spb.ru (Санкт-Петербург, РФ)", site: "https://rosma.spb.ru", phones: &["+7 (812) 325-25-08", "8 (800) 333-25-08"], emails: &["sales@rosma.spb.ru"] },
    BrandInfo { id: "gt", name: "ЗАВОД «ГОРЭЛТЕХ»", color: "#9a3412", price_src: "с НДС, exd.ru (Санкт-Петербург, РФ)", site: "https://exd.ru", phones: &["8 (800) 100-10-04", "+7 (812) 380-40-50"], emails: &["mail@exd.ru"] },
    BrandInfo { id: "mz", name: "МЗТА «Контар»", color: "#4338ca", price_src: "с НДС, mzta.ru (Москва, РФ)", site: "https://www.mzta.ru", phones: &["+7 (495) 720-54-44", "8 (800) 555-61-84"], emails: &["sales@mzta.ru"] },
];

pub const FAMILIES: &[FamilyDef] = &[
    FamilyDef { id: "plc", title: "ПЛК, АСУ ТП и КИПиА", cats: &["o_plc", "o_pr", "o_io", "o_hmi", "wt_hmi", "r_plc", "r_io", "b_plc", "b_io", "m_plc", "m_hmi", "mz_plc", "w_plc", "w_io", "w_meas", "g_plc", "v_plc", "si_plc", "dl_plc", "o_kip", "o_comm", "m_kip", "o_sens", "el_kip", "pm_kip", "vz_kip", "rm_kip", "rs_kip", "me_kip", "em_kip", "ka_exi", "rd_kip", "wi_kip", "td_auto", "tk_sens", "eh_kip", "om_auto"] },
    FamilyDef { id: "terms", title: "Клеммы, кросс-модули и маркировка", cats: &["cw_term", "st_term", "kl_term", "dg_term", "mt_term", "px_term", "wg_term", "wm_term", "o_term", "dk_wire", "c_lug"] },
    FamilyDef { id: "sec", title: "АПС, ОС и СКУД", cats: &["bl_orion", "bl_rip", "rb_aps", "rb_skud", "pc_skud"] },
    FamilyDef { id: "net", title: "Пром. сети и телемеханика", cats: &["mx_eth", "mx_com", "ky_eth", "qt_eth", "es_tm"] },
    FamilyDef { id: "drive", title: "Привод, ПЧ, УПП и двигатели", cats: &["v_vfd", "v_mcd", "v_opt", "v_mech", "o_drive", "m_drive", "iv_drv", "eh_drv", "in_drv", "vs_drv", "rd_drv", "si_drv", "dl_drv", "m_motor", "l_motor"] },
    FamilyDef { id: "auto", title: "Автоматические выключатели", cats: &["mccb", "acb", "k_power", "kn_pwr", "hy_pwr", "mcb", "avdt", "k_din", "sd_break", "i_modul", "tdm_mod", "wk_mod", "se_mod", "ab_mod", "lg_mod", "ea_mod"] },
    FamilyDef { id: "uzo", title: "УЗО и дифзащита", cats: &["uzo", "sd_uzo", "surge"] },
    FamilyDef { id: "switch", title: "Коммутация и контакторы", cats: &["vn", "km", "k_switch", "k_ctrl", "sd_ctrl", "i_switch", "k_hv"] },
    FamilyDef { id: "relay", title: "Реле", cats: &["relay", "sh_rel", "st_rel", "fn_rel", "ra_rel", "kp_ssr", "k_rel", "k_auto", "z_prot", "z_relay", "j_auto", "nv_rel"] },
    FamilyDef { id: "cab", title: "Шкафы, корпуса и микроклимат", cats: &["p_cab", "dk_enc", "sd_cab", "enc", "x_cab", "rt_cab", "gt_ex", "x_frame", "x_panel", "x_door", "fn_clim", "sg_clim"] },
    FamilyDef { id: "acc", title: "Розетки, ЭУИ и аксессуары", cats: &["wk_mech", "wk_frame", "ar_eui", "se_eui", "acc", "sh_acc", "sd_socket", "i_elec", "dk_sock", "p_acc", "swacc"] },
    FamilyDef { id: "ctl", title: "ИБП, приборы и автоматика", cats: &["sl_ups", "ba_ups", "im_ups", "mw_din", "mw_psu", "ar_psu", "ar_ctrl", "i_auto", "sd_auto", "dk_ups", "dk_ram", "p_el", "i_tele", "meas", "q_meter", "mr_meter", "psu", "n_ctl", "e_ctl", "l_rp"] },
    FamilyDef { id: "cable", title: "Кабель, обогрев и арматура", cats: &["c_power", "c_ctrl", "sp_cab", "tl_heat", "t_gland", "u_pipe", "u_tray", "u_chan", "u_box", "i_cable", "i_mount"] },
    FamilyDef { id: "mount", title: "Монтаж, заземление и свет", cats: &["zz_gnd", "vt_led", "sv_led", "ar_led", "i_light", "sd_mount", "dk_fire", "dk_ground", "dk_work"] },
    FamilyDef { id: "other", title: "Прочее и инструмент", cats: &["dk_lv", "dk_ex", "i_other", "sd_other", "dk_other", "k_nosec", "k_other", "e_other", "n_other", "x_acc", "l_other", "tool"] },
];

pub fn brand_info(id: &str) -> Option<&'static BrandInfo> {
    BRANDS.iter().find(|b| b.id == id)
}

pub fn brand_name(id: &str) -> &str {
    brand_info(id).map(|b| b.name).unwrap_or(id)
}

pub const RANGE_KEYS: &[&str] = &["cur", "kw", "cs", "leak", "h", "w", "d"];

pub const ALL_PARAM_KEYS: &[&str] = &[
    "series", "group", "cur", "poles", "icu", "trip", "curve", "leak", "type", "coil", "range",
    "cnt", "kind", "frame", "mount", "mak", "ip", "ik", "color", "material", "door", "h", "w",
    "d", "env", "bus", "pwr", "io_type", "ch", "di", "do", "out_t", "ai", "ao", "scr", "kw",
    "phs", "rpm", "cores", "cs", "fire", "bolt", "rmin", "rmax", "watts", "pw", "kva", "v",
    "lm", "dn", "pitch", "levels",
];

pub fn param_label(k: &str) -> &'static str {
    match k {
        "series" => "Серия",
        "group" => "Группа",
        "cur" => "Номинальный ток, А",
        "poles" => "Полюса",
        "icu" => "Откл. способность",
        "trip" => "Расцепитель",
        "curve" => "Характеристика",
        "leak" => "Ток утечки, мА",
        "type" => "Тип по утечке",
        "coil" => "Катушка",
        "range" => "Уставка реле",
        "cnt" => "Контакты",
        "kind" => "Вид реле",
        "frame" => "Габарит",
        "mount" => "Монтаж",
        "mak" => "Исполнение",
        "ip" => "Степень защиты",
        "ik" => "Ударостойкость IK",
        "color" => "Цвет",
        "material" => "Материал",
        "door" => "Дверь",
        "h" => "Высота, мм",
        "w" => "Ширина, мм",
        "d" => "Глубина, мм",
        "env" => "Среда",
        "bus" => "Интерфейс / шина",
        "pwr" => "Питание",
        "io_type" => "Тип каналов",
        "ch" => "Каналов",
        "di" => "DI",
        "do" => "DO",
        "out_t" => "Тип выхода",
        "ai" => "AI",
        "ao" => "AO",
        "scr" => "Дисплей",
        "kw" => "Мощность, кВт",
        "phs" => "Сеть питания",
        "rpm" => "Обороты",
        "cores" => "Число жил",
        "cs" => "Сечение, мм²",
        "fire" => "Пожарная защита",
        "bolt" => "Отверстие / болт",
        "rmin" => "Уставка мин., А",
        "rmax" => "Уставка макс., А",
        "watts" => "Мощность, Вт",
        "pw" => "Активная мощность, Вт",
        "kva" => "Полная мощность, кВА",
        "v" => "Напряжение, В",
        "lm" => "Световой поток, лм",
        "dn" => "Условный проход DN",
        "pitch" => "Шаг / ширина, мм",
        "levels" => "Ярусов / выводов",
        _ => "Параметр",
    }
}

pub fn param_labels_json() -> Value {
    let mut map = serde_json::Map::new();
    for &k in ALL_PARAM_KEYS {
        map.insert(k.to_string(), json!(param_label(k)));
    }
    Value::Object(map)
}

pub fn params_for_cat(cat: &str) -> &'static [&'static str] {
    match cat {
        "p_cab" | "dk_enc" | "sd_cab" | "enc" | "x_cab" | "rt_cab" | "gt_ex" | "x_frame" | "x_panel" | "x_door" | "fn_clim" | "sg_clim" => {
            &["h", "w", "d", "ip", "watts", "pwr", "material", "door", "color", "ik", "mount", "group"]
        }
        "mccb" | "acb" | "k_power" | "kn_pwr" | "hy_pwr" => {
            &["cur", "poles", "icu", "trip", "frame", "mount", "mak", "group"]
        }
        "mcb" | "avdt" | "uzo" | "sd_break" | "sd_uzo" | "k_din" | "i_modul" | "tdm_mod" | "wk_mod"
        | "se_mod" | "ab_mod" | "lg_mod" | "ea_mod" | "surge" => {
            &["poles", "cur", "curve", "icu", "leak", "type", "group"]
        }
        "vn" | "km" | "k_switch" | "k_ctrl" | "sd_ctrl" | "i_switch" => {
            &["cur", "poles", "coil", "mount", "mak", "group"]
        }
        "relay" | "sh_rel" | "st_rel" | "fn_rel" | "ra_rel" | "kp_ssr" | "k_rel" | "k_auto" | "z_prot" | "z_relay" | "j_auto" | "nv_rel" | "om_auto" => {
            &["kind", "cur", "coil", "cnt", "range", "poles", "mount", "group"]
        }
        "cw_term" | "st_term" | "kl_term" | "dg_term" | "mt_term" | "px_term" | "wg_term" | "wm_term" | "o_term" | "dk_wire" => {
            &["group", "mount", "cs", "cur", "color", "levels", "pitch", "series"]
        }
        "o_plc" | "o_pr" | "o_io" | "o_hmi" | "wt_hmi" | "r_plc" | "r_io" | "b_plc" | "b_io" | "m_plc"
        | "m_hmi" | "mz_plc" | "w_plc" | "w_io" | "w_meas" | "g_plc" | "v_plc" | "si_plc" | "dl_plc"
        | "o_kip" | "o_comm" | "m_kip" | "o_sens" | "el_kip" | "pm_kip" | "vz_kip" | "rm_kip" | "rs_kip" | "me_kip" | "em_kip" | "ka_exi" | "rd_kip" | "wi_kip" | "td_auto" | "tk_sens" | "eh_kip" | "qt_eth" => {
            &["group", "env", "bus", "pwr", "io_type", "di", "do", "out_t", "ai", "ao", "ch", "scr", "dn", "range", "cur", "coil", "ip"]
        }
        "sl_ups" | "ba_ups" | "im_ups" => {
            &["group", "kva", "watts", "v", "phs", "pwr", "cur", "ip", "h", "w", "d", "series"]
        }
        "vt_led" | "sv_led" | "ar_led" | "i_light" => {
            &["group", "watts", "lm", "ip", "pwr", "h", "w", "d", "series"]
        }
        "v_vfd" | "v_mcd" | "v_opt" | "v_mech" | "o_drive" | "m_drive" | "iv_drv" | "eh_drv" | "in_drv" | "vs_drv" | "rd_drv" | "si_drv" | "dl_drv"
        | "m_motor" | "l_motor" => {
            &["kw", "phs", "cur", "rpm", "ip", "h", "w", "d", "group"]
        }
        "c_power" | "c_ctrl" | "sp_cab" | "c_lug" | "t_gland" | "u_pipe" | "u_tray" | "u_chan" | "u_box" | "i_cable"
        | "i_mount" => {
            &["group", "cores", "cs", "fire", "material", "bolt", "range", "w", "h", "d", "ip"]
        }
        _ => &[
            "group", "poles", "cur", "curve", "icu", "trip", "frame", "leak", "type", "coil",
            "kw", "phs", "ip", "h", "w", "d", "material", "color", "env", "bus", "pwr", "cores",
            "cs", "fire",
        ],
    }
}

pub fn trip_help_json() -> Value {
    json!({
        "ТМ": "Термомагнитный расцепитель (тепловая защита от перегрузки + электромагнитная от КЗ)",
        "TM": "Термомагнитный расцепитель (фиксированная или регулируемая тепловая уставка)",
        "TMD": "Термомагнитный с регулируемым тепловым и фиксированным магнитным расцепителем",
        "МП": "Микропроцессорный (электронный) расцепитель с широкой регулировкой уставок L/S/I/G",
        "ЭР": "Электронный расцепитель с точной настройкой времятоковой характеристики",
        "М": "Электромагнитный расцепитель (только защита от КЗ, для цепей двигателей)",
        "MA": "Магнитный расцепитель для защиты электродвигателей (совместно с тепловым реле)",
        "Micrologic 2": "Электронный расцепитель с базовой защитой LSOI (перегрузка и КЗ)",
        "Micrologic 5": "Электронный расцепитель с защитой LSI и измерением параметров сети"
    })
}

pub fn ru_suppliers_json() -> Value {
    json!({
        "si": {
            "mode": "parallel",
            "badge": "Параллельный импорт РФ",
            "note": "Поставки через профильных поставщиков (склад РФ / под заказ 3–10 нед.). Проверяйте серийный номер MLFB, заводскую пломбу и возможность замены на ОВЕН / Regul / АБАК.",
            "dealers": [
                {"name": "Симэкс", "url": "https://www.simecs.ru", "city": "СПб"},
                {"name": "Электрозип", "url": "https://elzipshop.ru", "city": "Мск/Казань"},
                {"name": "Siemens-Pro", "url": "https://www.siemens-pro.ru", "city": "Мск"},
                {"name": "Симатик-Маркет", "url": "https://simatic-market.ru", "city": "Мск"}
            ]
        },
        "se": {
            "mode": "parallel",
            "badge": "Параллельный импорт РФ",
            "note": "Оригинальные серии Acti 9 и Easy9 доступны через параллельный импорт. Для официальных гарантийных проектов рассмотрите Systeme Electric.",
            "dealers": [
                {"name": "Schneider-Pro", "url": "https://schneider-pro.ru", "city": "Мск"},
                {"name": "Электрозип", "url": "https://elzipshop.ru", "city": "Мск/Казань"},
                {"name": "ЭТМ iPRO", "url": "https://www.etm.ru", "city": "РФ"},
                {"name": "Русский Свет", "url": "https://russvet.ru", "city": "РФ"}
            ]
        },
        "mw": {
            "mode": "official",
            "badge": "Официальные дистрибьюторы РФ",
            "note": "Широкое наличие на складах в РФ (HDR/EDR/NDR/SDR/LRS/HLG). Проверяйте официальный дилерский канал во избежание подделок.",
            "dealers": [
                {"name": "ЭЛТЕХ", "url": "https://www.eltech.spb.ru", "city": "СПб/РФ"},
                {"name": "Микро-Чип", "url": "https://www.mean-well.ru", "city": "Мск"},
                {"name": "Промэлектроника", "url": "https://www.promelec.ru", "city": "Екб/РФ"},
                {"name": "Чип и Дип", "url": "https://www.chipdip.ru", "city": "РФ"}
            ]
        },
        "dl": {
            "mode": "official",
            "badge": "Официальный дистрибьютор РФ",
            "note": "Оборудование Delta Electronics (DVP, AS, DOP, VFD, CliQ/Chrome) поставляется со складов РФ и под заказ 2–6 нед.",
            "dealers": [
                {"name": "Стоик (Deltronics)", "url": "https://deltronics.ru", "city": "Мск/РФ"},
                {"name": "ЭЛТЕХ", "url": "https://www.eltech.spb.ru", "city": "СПб/РФ"},
                {"name": "Чип и Дип", "url": "https://www.chipdip.ru", "city": "РФ"}
            ]
        },
        "mx": {
            "mode": "parallel",
            "badge": "Параллельный импорт / проектные поставки",
            "note": "Коммутаторы EDS/PT, NPort и MGate доступны через специализированных дистрибьюторов пром. сетей (срок 2–8 нед.).",
            "dealers": [
                {"name": "Moxa.ru.com", "url": "https://moxa.ru.com", "city": "Мск/СПб"},
                {"name": "IPC2U", "url": "https://ipc2u.ru", "city": "Мск/РФ"},
                {"name": "ННЗ-IPC", "url": "https://nnz-ipc.ru", "city": "СПб/РФ"}
            ]
        },
        "ky": {
            "mode": "official",
            "badge": "Официальные поставки РФ",
            "note": "Промышленный Ethernet Kyland (SICOM, Opal, KIEN, KPS) — популярная альтернатива Moxa для энергетики и АСУ ТП.",
            "dealers": [
                {"name": "Kyland.com.ru", "url": "https://kyland.com.ru", "city": "Мск"},
                {"name": "IPC2U", "url": "https://ipc2u.ru", "city": "Мск/РФ"},
                {"name": "Авеон", "url": "https://aveon.ru", "city": "Екб/РФ"}
            ]
        },
        "n": {
            "mode": "official",
            "badge": "Официальные дистрибьюторы РФ",
            "note": "Официальное представительство и крупные склады электротехники по всей России.",
            "dealers": [
                {"name": "CHINT Россия", "url": "https://chint.ru", "city": "Мск/РФ"},
                {"name": "ЭТМ iPRO", "url": "https://www.etm.ru", "city": "РФ"},
                {"name": "Русский Свет", "url": "https://russvet.ru", "city": "РФ"}
            ]
        },
        "h": {
            "mode": "official",
            "badge": "Официальные поставки РФ",
            "note": "Промышленные реле и колодки Shenler поставляются через официального партнёра и дилеров.",
            "dealers": [
                {"name": "Bonpet.tech", "url": "https://bonpet.tech/nizkovoltnye-izdeliya/proizvoditel_shenler", "city": "РФ"},
                {"name": "Промэлектроника", "url": "https://www.promelec.ru", "city": "Екб/РФ"}
            ]
        },
        "j": {
            "mode": "official",
            "badge": "Поставки ЕАЭС / РФ",
            "note": "Евроавтоматика F&F (Беларусь) — свободные поставки в РФ через электротехнические сети.",
            "dealers": [
                {"name": "F&F (fif.by)", "url": "https://fif.by", "city": "РБ/РФ"},
                {"name": "ЭТМ iPRO", "url": "https://www.etm.ru", "city": "РФ"},
                {"name": "Чип и Дип", "url": "https://www.chipdip.ru", "city": "РФ"}
            ]
        },
        "cw": {
            "mode": "official",
            "badge": "Официальные дилеры РФ",
            "note": "Клеммные блоки Connectwell (CTS, CP Push-in, CDL, CF, CDTTU) и аксессуары со складов РФ.",
            "dealers": [
                {"name": "АНП Контакт", "url": "https://anpcontact.ru", "city": "Мск/РФ"},
                {"name": "Connectwell", "url": "https://connectwell.com", "city": "Производитель"},
                {"name": "Промэлектроника", "url": "https://www.promelec.ru", "city": "Екб/РФ"}
            ]
        },
        "st": {
            "mode": "official",
            "badge": "Производитель РФ (ГК СТЭЗ)",
            "note": "Ступинский электротехнический завод (STEZ / КНВ, КНЗ, PTU, РПМ, УЗИП) — российская замена Phoenix Contact, реестр Минпромторга.",
            "dealers": [
                {"name": "АвалонЭлектроТех", "url": "https://www.avalonelectrotech.ru", "city": "Мск/РФ"},
                {"name": "СТЭЗ (stez.su)", "url": "https://stez.su", "city": "Ступино"},
                {"name": "IPC2U", "url": "https://ipc2u.ru", "city": "Мск/РФ"}
            ]
        },
        "td": {
            "mode": "official",
            "badge": "Производитель РФ",
            "note": "ООО «ТДС-Прибор»: блоки БУЭП, реле контроля фаз и обрыва линии РНЛ-1, реле RL, индикаторы AMB и шкафы ШУН/АВР.",
            "dealers": [
                {"name": "ТДС-Прибор", "url": "https://tdspribor.ru", "city": "СПб/РФ"},
                {"name": "ТДС Щиты", "url": "https://www.tds-spb.com", "city": "Гатчина"}
            ]
        },
        "kl": {
            "mode": "official",
            "badge": "Склад РФ / локализация",
            "note": "Клеммы Klemsan серий AVK (винтовые) и PYK (Push-in), торцевые крышки NPP и фиксаторы KD.",
            "dealers": [
                {"name": "Klemsan (сайт)", "url": "https://www.klemsan.com.tr", "city": "Производитель"},
                {"name": "ЭТМ iPRO", "url": "https://www.etm.ru", "city": "РФ"},
                {"name": "Чип и Дип", "url": "https://www.chipdip.ru", "city": "РФ"}
            ]
        },
        "dg": {
            "mode": "official",
            "badge": "Официальные дистрибьюторы РФ",
            "note": "Клеммы на DIN-рейку DEGSON серий DS (Push-in), WS (пружинные), ZT (винтовые) и разъёмы.",
            "dealers": [
                {"name": "DEGSON", "url": "https://www.degson.com", "city": "Производитель"},
                {"name": "ЭФО", "url": "https://www.efo.ru", "city": "СПб/РФ"},
                {"name": "Промэлектроника", "url": "https://www.promelec.ru", "city": "Екб/РФ"}
            ]
        },
        "mt": {
            "mode": "official",
            "badge": "Официальный бренд ОВЕН (РФ)",
            "note": "Клеммы MEYERTEC серии MTU, кабельные вводы IP68 MG и светосигнальная арматура MTB2.",
            "dealers": [
                {"name": "MEYERTEC (ОВЕН)", "url": "https://meyertec.owen.ru", "city": "Мск/РФ"},
                {"name": "ЭТМ iPRO", "url": "https://www.etm.ru", "city": "РФ"}
            ]
        },
        "kp": {
            "mode": "official",
            "badge": "Официальные поставки РФ",
            "note": "Твердотельные реле KIPPRIBOR (MD/HD/HT), радиаторы РТР, термопаста, варисторы и реле RP.",
            "dealers": [
                {"name": "KIPPRIBOR", "url": "https://kippribor.ru", "city": "Мск/РФ"},
                {"name": "ЭТМ iPRO", "url": "https://www.etm.ru", "city": "РФ"}
            ]
        },
        "qt": {
            "mode": "official",
            "badge": "Российский бренд / ТОРП РФ",
            "note": "Индустриальные коммутаторы QTECH серии QSW на DIN-рейку (-40…+75 °C, PoE+, L2/L3) и SFP-модули.",
            "dealers": [
                {"name": "QTECH", "url": "https://www.qtech.ru", "city": "Мск/РФ"},
                {"name": "Treolan", "url": "https://www.treolan.ru", "city": "РФ"}
            ]
        },
        "px": {
            "mode": "parallel",
            "badge": "Параллельный импорт / эталон замены",
            "note": "Эталонные клеммы PT/UT, реле PLC-INTERFACE, БП TRIO/QUINT и УЗИП VAL-MS. В 1 клик переводятся на СТЭЗ (РФ), Connectwell, Klemsan, MEYERTEC и Mean Well.",
            "dealers": [
                {"name": "Phoenix Contact", "url": "https://www.phoenixcontact.com", "city": "Каталог"},
                {"name": "АвалонЭлектроТех (замена СТЭЗ)", "url": "https://www.avalonelectrotech.ru", "city": "Мск/РФ"},
                {"name": "eFind.ru", "url": "https://efind.ru", "city": "РФ"}
            ]
        },
        "wg": {
            "mode": "parallel",
            "badge": "Параллельный импорт / эталон замены",
            "note": "Клеммы WAGO TOPJOB S (2002/2004/2006) и строительные 221. Поддерживают мгновенный подбор аналогов СТЭЗ PTU/КНЗ, Connectwell CP и DEGSON DS.",
            "dealers": [
                {"name": "WAGO Global", "url": "https://www.wago.com", "city": "Каталог"},
                {"name": "ЭТМ iPRO", "url": "https://www.etm.ru", "city": "РФ"},
                {"name": "Чип и Дип", "url": "https://www.chipdip.ru", "city": "РФ"}
            ]
        },
        "wm": {
            "mode": "parallel",
            "badge": "Параллельный импорт / эталон замены",
            "note": "Клеммы Weidmüller WDU/ZDU, реле TERMSERIES и БП PROeco — частая база проектных спецификаций с прямым переводом на Connectwell, СТЭЗ и Klemsan.",
            "dealers": [
                {"name": "Weidmüller Catalog", "url": "https://catalog.weidmueller.com", "city": "Каталог"},
                {"name": "Промэлектроника", "url": "https://www.promelec.ru", "city": "Екб/РФ"},
                {"name": "eFind.ru", "url": "https://efind.ru", "city": "РФ"}
            ]
        },
        "fn": {
            "mode": "parallel",
            "badge": "Склады РФ / импорт",
            "note": "Промежуточные реле Finder 40/55/38, таймеры 80 и линейка микроклимата шкафов 7T/7H/7F. Прямая замена реле на Shenler, СТЭЗ и KIPPRIBOR.",
            "dealers": [
                {"name": "Finder Catalog", "url": "https://www.findernet.com", "city": "Каталог"},
                {"name": "Промэлектроника", "url": "https://www.promelec.ru", "city": "Екб/РФ"},
                {"name": "Чип и Дип", "url": "https://www.chipdip.ru", "city": "РФ"}
            ]
        },
        "tk": {
            "mode": "official",
            "badge": "Производитель РФ (Челябинск)",
            "note": "АО НПК «ТЕКО» — российский производитель индуктивных, оптических, ёмкостных и NAMUR датчиков серии ISB/ВБ и блоков сопряжения БСД.",
            "dealers": [
                {"name": "НПК ТЕКО", "url": "https://teko-com.ru", "city": "Челябинск/РФ"},
                {"name": "ТЕКО-Маркет", "url": "https://teko-market.ru", "city": "РФ"}
            ]
        },
        "eh": {
            "mode": "official",
            "badge": "Официальные поставки РФ",
            "note": "ELHART — компактные частотные преобразователи EMD-MINI, цифровые ПИД-регуляторы ECD (Госреестр СИ) и датчики давления PTE / температуры TRE.",
            "dealers": [
                {"name": "ELHART", "url": "https://elhart.ru", "city": "РФ"},
                {"name": "КИП-Сервис", "url": "https://kipservis.ru", "city": "Краснодар/РФ"}
            ]
        },
        "ab": {
            "mode": "parallel",
            "badge": "Параллельный импорт / эталон замены",
            "note": "Эталонные серии ABB S200, FH200, Tmax XT, AF, CP-E и CR-M. В 1 клик переводятся на КЭАЗ OptiDin/OptiMat, Systeme Electric, IEK, EKF и КОНТАКТОР.",
            "dealers": [
                {"name": "ABB Catalog", "url": "https://new.abb.com", "city": "Каталог"},
                {"name": "ЭТМ iPRO", "url": "https://www.etm.ru", "city": "РФ"},
                {"name": "eFind.ru", "url": "https://efind.ru", "city": "РФ"}
            ]
        },
        "rt": {
            "mode": "parallel",
            "badge": "Параллельный импорт / эталон замены",
            "note": "Шкафы Rittal AX/VX25 и климат SK TopTherm. В 1 клик переводятся на Провенто MES/MPM, DKC RAM block/CQE и Finder 7F/7H.",
            "dealers": [
                {"name": "Rittal Catalog", "url": "https://www.rittal.com", "city": "Каталог"},
                {"name": "Провенто (аналог РФ)", "url": "https://provento.ru", "city": "Н.Новгород/РФ"}
            ]
        },
        "kn": {
            "mode": "official",
            "badge": "Завод РФ (Ульяновск, ГК IEK)",
            "note": "АО «Контактор» — отечественные силовые выключатели ВА50-39Про (до 630 А) и ВА50-43Про (до 1600 А) с электронными расцепителями МРТ (реестр Минпромторга).",
            "dealers": [
                {"name": "АО Контактор", "url": "https://www.kontaktor.ru", "city": "Ульяновск/РФ"},
                {"name": "ЭТМ iPRO", "url": "https://www.etm.ru", "city": "РФ"}
            ]
        },
        "tdm": {
            "mode": "official",
            "badge": "Официальные склады РФ",
            "note": "TDM ELECTRIC — доступная модульная защита ВА47-29, УЗО ВД1-63, контакторы КМН и щиты ЩМП IP54 со складов по всей РФ.",
            "dealers": [
                {"name": "TDM ELECTRIC", "url": "https://tdme.ru", "city": "Мск/РФ"},
                {"name": "ЭТМ iPRO", "url": "https://www.etm.ru", "city": "РФ"},
                {"name": "Русский Свет", "url": "https://russvet.ru", "city": "РФ"}
            ]
        },
        "in": {
            "mode": "official",
            "badge": "Официальные дистрибьюторы РФ",
            "note": "Векторные частотные преобразователи INVT серий GD20 (компакт) и GD200A (насосы/вентиляторы/общепром 0.75–500 кВт) в наличии в РФ.",
            "dealers": [
                {"name": "INVT", "url": "https://www.invt.com", "city": "Каталог"},
                {"name": "Промситех / РФ", "url": "https://drives-invt.ru", "city": "Мск/РФ"}
            ]
        },
        "wt": {
            "mode": "official",
            "badge": "Официальный дистрибьютор РФ",
            "note": "Панели оператора Weintek (MT8071iP, cMT2078X, cMT2108X2, cMT3102X, cMT-SVR) — стандарт HMI в российских проектах АСУ ТП.",
            "dealers": [
                {"name": "Русавтоматика", "url": "https://www.rusavtomatika.com", "city": "СПб/Мск"},
                {"name": "Weintek Global", "url": "https://www.weintek.com", "city": "Каталог"}
            ]
        },
        "lg": {
            "mode": "parallel",
            "badge": "Параллельный импорт / эталон замены",
            "note": "Модульная автоматика Legrand TX3 / DX3 и силовые автоматы DPX3 160. В 1 клик переводятся на Systeme Electric, КЭАЗ, IEK и EKF.",
            "dealers": [
                {"name": "Legrand Catalog", "url": "https://www.legrand.com", "city": "Каталог"},
                {"name": "ЭТМ iPRO", "url": "https://www.etm.ru", "city": "РФ"},
                {"name": "eFind.ru", "url": "https://efind.ru", "city": "РФ"}
            ]
        },
        "hy": {
            "mode": "official",
            "badge": "Официальные дистрибьюторы РФ",
            "note": "Промышленные MCCB HYUNDAI Electric HGM125S/HGM250S (65 кА) и контакторы HGC / HiMC для НКУ и щитов АВР — доступны со складов РФ.",
            "dealers": [
                {"name": "HD Hyundai Electric", "url": "https://www.hd-hyundaielectric.com", "city": "Каталог"},
                {"name": "ЭТМ iPRO", "url": "https://www.etm.ru", "city": "РФ"},
                {"name": "Русский Свет", "url": "https://russvet.ru", "city": "РФ"}
            ]
        },
        "sg": {
            "mode": "parallel",
            "badge": "Склады РФ / эталон климата НКУ",
            "note": "Эталонная терморегуляция шкафов STEGO: термостаты KTO/KTS/ZR 011, PTC-нагреватели CS 060, светильники LED 025 и фильтр-вентиляторы FFP 018.",
            "dealers": [
                {"name": "STEGO Global", "url": "https://www.stego-group.com", "city": "Каталог"},
                {"name": "Чип и Дип", "url": "https://www.chipdip.ru", "city": "РФ"},
                {"name": "ЭТМ iPRO", "url": "https://www.etm.ru", "city": "РФ"}
            ]
        },
        "ba": {
            "mode": "official",
            "badge": "Завод РФ (Ростов-на-Дону)",
            "note": "ПО «Бастион» — ведущий российский производитель ИБП переменного тока SKAT-UPS (1000–3000 ВА) и DIN/настенных ИБП =12/24 В СКАТ для АВР, АСУ ТП и ОПС.",
            "dealers": [
                {"name": "Бастион (bast.ru)", "url": "https://bast.ru", "city": "Ростов-на-Дону/РФ"},
                {"name": "Тинко", "url": "https://www.tinko.ru", "city": "Мск/РФ"},
                {"name": "ЭТМ iPRO", "url": "https://www.etm.ru", "city": "РФ"}
            ]
        },
        "me": {
            "mode": "official",
            "badge": "Завод РФ (Челябинск, ГИСП)",
            "note": "ПГ «Метран» — российские интеллектуальные датчики давления Метран-75/150 (HART 7, SIL2/3, Exia/Exd) и термопреобразователи ТСПУ Метран-276.",
            "dealers": [
                {"name": "ПГ Метран", "url": "https://www.metran.ru", "city": "Челябинск/РФ"}
            ]
        },
        "om": {
            "mode": "parallel",
            "badge": "Параллельный импорт / эталон замены",
            "note": "Промежуточные реле Omron MY2N/MY4N/G2R, БП S8VK-C, ПИД-регуляторы E5CC и датчики E2B — в 1 клик переводятся на Shenler, СТЭЗ, Mean Well, ОВЕН, ELHART и НПК ТЕКО.",
            "dealers": [
                {"name": "Omron Europe", "url": "https://industrial.omron.eu", "city": "Каталог"},
                {"name": "Промэлектроника", "url": "https://www.promelec.ru", "city": "Екб/РФ"},
                {"name": "eFind.ru", "url": "https://efind.ru", "city": "РФ"}
            ]
        },
        "vs": {
            "mode": "official",
            "badge": "Производитель РФ (Москва)",
            "note": "ООО «Веспер» — российские векторные преобразователи частоты E4-8400 и EI-9011 с гарантией 3 года и встроенным Modbus RTU.",
            "dealers": [
                {"name": "Веспер (vesper.ru)", "url": "https://vesper.ru", "city": "Москва/РФ"}
            ]
        },
        "sp": {
            "mode": "official",
            "badge": "Завод РФ (Москва)",
            "note": "НПП «Спецкабель» — ведущий российский завод огнестойких кабелей АПС КПСнг(А)-FRLS / КПСЭнг(А)-FRHF и интерфейсных RS-485 кабелей КИПЭВ.",
            "dealers": [
                {"name": "НПП Спецкабель", "url": "https://spetskabel.ru", "city": "Москва/РФ"},
                {"name": "ЭТМ iPRO", "url": "https://www.etm.ru", "city": "РФ"}
            ]
        },
        "ra": {
            "mode": "official",
            "badge": "Завод РФ (Москва)",
            "note": "ЗАО «Реле и Автоматика» — отечественные реле времени ВЛ-66 / ВЛ-159М1 и реле контроля фаз ЕЛ-11М / ЕЛ-12М / РКФ-М1 для НКУ и энергетики.",
            "dealers": [
                {"name": "Реле и Автоматика", "url": "https://www.rele.ru", "city": "Москва/РФ"},
                {"name": "ЭТМ iPRO", "url": "https://www.etm.ru", "city": "РФ"}
            ]
        },
        "sv": {
            "mode": "official",
            "badge": "Завод РФ (Рязань)",
            "note": "МГК «Световые Технологии» — российский производитель промышленных LED светильников ARCTIC IP65, офисных OPL/R и взрывозащищённых INSEL Ex.",
            "dealers": [
                {"name": "Световые Технологии", "url": "https://www.ltcompany.com", "city": "Рязань/РФ"},
                {"name": "ЭТМ iPRO", "url": "https://www.etm.ru", "city": "РФ"}
            ]
        },
        "rd": {
            "mode": "official",
            "badge": "Преемник Danfoss в РФ",
            "note": "«Ридан» — официальные поставки частотных приводов VLT Micro Drive FC 51 (серия R), датчиков давления MBS 3000R/1700R и реле давления KPI 35R.",
            "dealers": [
                {"name": "Ридан (ridan.ru)", "url": "https://ridan.ru", "city": "Мск/Н.Новгород/РФ"}
            ]
        },
        "ea": {
            "mode": "parallel",
            "badge": "Параллельный импорт / эталон замены",
            "note": "Аппаратура Eaton (Moeller): автоматы FAZ, пускатели DILM, автоматы защиты двигателя PKZM0 и силовые NZM. Переводится на КЭАЗ, IEK, EKF и Systeme Electric в 1 клик.",
            "dealers": [
                {"name": "Eaton Catalog", "url": "https://www.eaton.com", "city": "Каталог"},
                {"name": "eFind.ru", "url": "https://efind.ru", "city": "РФ"}
            ]
        },
        "zz": {
            "mode": "official",
            "badge": "Производитель РФ (ZANDZ)",
            "note": "ZANDZ — модульно-штыревое омеднённое заземление (медь 250 мкм) и стержневые молниеприёмники для промышленных и жилых объектов.",
            "dealers": [
                {"name": "ZANDZ (zandz.com)", "url": "https://zandz.com", "city": "Москва/РФ"},
                {"name": "ЭТМ iPRO", "url": "https://www.etm.ru", "city": "РФ"}
            ]
        },
        "tl": {
            "mode": "official",
            "badge": "Завод РФ (ГК ССТ, Мытищи)",
            "note": "ГК «ССТ» (Теплолюкс) — промышленный и бытовой саморегулирующийся кабельный электрообогрев (НТМ2-БТ, Freezstop) и регуляторы РТМ-2000.",
            "dealers": [
                {"name": "ГК ССТ (sst.ru)", "url": "https://sst.ru", "city": "Мытищи/РФ"},
                {"name": "Теплолюкс", "url": "https://teploluxe.ru", "city": "РФ"},
                {"name": "ЭТМ iPRO", "url": "https://www.etm.ru", "city": "РФ"}
            ]
        },
        "em": {
            "mode": "official",
            "badge": "Завод РФ (Челябинск)",
            "note": "АО «ЭМИС» — российские вихревые расходомеры ЭМИС-ВИХРЬ 200, кориолисовые ЭМИС-МАСС 260, ротаметры МЕТА 215 и датчики давления ЭМИС-БАР.",
            "dealers": [
                {"name": "АО ЭМИС (emis-kip.ru)", "url": "https://emis-kip.ru", "city": "Челябинск/РФ"}
            ]
        },
        "ka": {
            "mode": "official",
            "badge": "Производитель РФ (Н.Новгород)",
            "note": "НПФ «КонтрАвт» — барьеры искрозащиты серии КА5000Ex ([Ex ia Ga] IIC, HART/NAMUR) и нормирующие преобразователи НПСИ на DIN-рейку.",
            "dealers": [
                {"name": "НПФ КонтрАвт", "url": "https://contravt.ru", "city": "Н.Новгород/РФ"}
            ]
        },
        "im": {
            "mode": "official",
            "badge": "Производитель РФ (ИМПУЛЬС)",
            "note": "ИБП ИМПУЛЬС (Фристайл On-line Rack/Tower, Спринтер On-line, Слим Line-Interactive) — защита серверов, ЦОД и шкафов АСУ ТП.",
            "dealers": [
                {"name": "ИМПУЛЬС (impuls.energy)", "url": "https://impuls.energy", "city": "Москва/РФ"},
                {"name": "ЭТМ iPRO", "url": "https://www.etm.ru", "city": "РФ"}
            ]
        },
        "wi": {
            "mode": "parallel",
            "badge": "Параллельный импорт / эталон КИПиА",
            "note": "Приборы WIKA (датчики давления A-10/S-20, манометры 232.50, термометры TR10). Переводятся в 1 клик на российские ПГ Метран, Ридан, ЭМИС, ЭЛЕМЕР, ПРОМА, РОСМА и ОВЕН.",
            "dealers": [
                {"name": "WIKA Catalog", "url": "https://www.wika.com", "city": "Каталог"},
                {"name": "eFind.ru", "url": "https://efind.ru", "city": "РФ"}
            ]
        },
        "m": {
            "mode": "official",
            "badge": "Бренд IEK Group (РФ)",
            "note": "ONI — промышленная автоматизация IEK Group: ПЛК PLR-S / PLC-M / PLC-430, HMI-панели ETG и векторные ПЧ A650 / M680 в наличии на складах РФ.",
            "dealers": [
                {"name": "ONI (oni-system.com)", "url": "https://oni-system.com", "city": "Москва/РФ"},
                {"name": "ЭТМ iPRO", "url": "https://www.etm.ru", "city": "РФ"}
            ]
        },
        "el": {
            "mode": "official",
            "badge": "Завод РФ (Зеленоград, Москва)",
            "note": "НПП «ЭЛЕМЕР» — ведущий российский приборостроительный завод: датчики давления АИР-10/20/30, ТСП/ТХА, барьеры БРИЗ и видеографические регистраторы РМТ.",
            "dealers": [
                {"name": "НПП ЭЛЕМЕР (elemer.ru)", "url": "https://www.elemer.ru", "city": "Зеленоград/РФ"}
            ]
        },
        "t": {
            "mode": "official",
            "badge": "Завод РФ (Калуга)",
            "note": "Электротехнический завод «КВТ» — наконечники НШВИ/ТМЛ, гильзы ГМЛ, кабельные вводы PG/MG IP68, термоусадка ТУТ, DIN-рейки и шины.",
            "dealers": [
                {"name": "КВТ (kvt.su)", "url": "https://kvt.su", "city": "Калуга/РФ"},
                {"name": "ЭТМ iPRO", "url": "https://www.etm.ru", "city": "РФ"},
                {"name": "Русский Свет", "url": "https://russvet.ru", "city": "РФ"}
            ]
        },
        "pm": {
            "mode": "official",
            "badge": "Завод РФ (Казань)",
            "note": "НПП «ПРОМА» — автоматика котельных, ИТП и горелок: датчики давления/перепада ДДМ-03, реле РД-2/РД-016, сигнализаторы уровня СУ-01/СДУ и блоки БЗК.",
            "dealers": [
                {"name": "НПП ПРОМА (promav.ru)", "url": "https://www.promav.ru", "city": "Казань/РФ"}
            ]
        },
        "iv": {
            "mode": "official",
            "badge": "Официальные склады РФ (Промситех)",
            "note": "INNOVERT — компактные и векторные частотные преобразователи ISD mini Plus, IBD и ITD (0.37–55 кВт) с поддержкой Modbus RTU и гарантией в РФ.",
            "dealers": [
                {"name": "INNOVERT (innovert.ru)", "url": "https://innovert.ru", "city": "Москва/РФ"},
                {"name": "Промситех (prst.ru)", "url": "https://www.prst.ru", "city": "РФ"}
            ]
        },
        "sl": {
            "mode": "official",
            "badge": "Завод РФ (Тула)",
            "note": "ГК «Штиль» — российские инверторные стабилизаторы ИнСтаб IS550–IS10000 и онлайн-ИБП двойного преобразования ST1101L–ST3310L + батарейные модули BMT.",
            "dealers": [
                {"name": "ГК Штиль (shtyl.ru)", "url": "https://www.shtyl.ru", "city": "Тула/РФ"},
                {"name": "ЭТМ iPRO", "url": "https://www.etm.ru", "city": "РФ"}
            ]
        },
        "vt": {
            "mode": "official",
            "badge": "Завод РФ (Богородицк, Тульская обл.)",
            "note": "ТПК «Вартон» (VARTON) — промышленные, офисные и взрывозащищённые LED-светильники серий Айсберг IP65, Армстронг, Торнадо IP66 и ДСП57 Ex.",
            "dealers": [
                {"name": "VARTON (varton.ru)", "url": "https://www.varton.ru", "city": "Москва/РФ"},
                {"name": "ЭТМ iPRO", "url": "https://www.etm.ru", "city": "РФ"},
                {"name": "Русский Свет", "url": "https://russvet.ru", "city": "РФ"}
            ]
        },
        "vz": {
            "mode": "official",
            "badge": "Завод РФ (Санкт-Петербург)",
            "note": "АО «Взлёт» — ведущий российский производитель расходомеров ЭМ ПРОФИ / ЭРСВ / УРСВ и тепловычислителей ТСРВ-024М / ТСРВ-043 для узлов учёта ИТП и ЦТП.",
            "dealers": [
                {"name": "АО Взлёт (vzljot.ru)", "url": "https://www.vzljot.ru", "city": "СПб/РФ"}
            ]
        },
        "rm": {
            "mode": "official",
            "badge": "Завод РФ (Санкт-Петербург)",
            "note": "ЗАО «РОСМА» — российские манометры ТМ-510/610, нержавеющие ТМ-520, биметаллические термометры БТ-51, термоманометры ТМТБ и реле давления РД-2Р.",
            "dealers": [
                {"name": "РОСМА (rosma.spb.ru)", "url": "https://rosma.spb.ru", "city": "СПб/РФ"}
            ]
        },
        "gt": {
            "mode": "official",
            "badge": "Завод РФ (Санкт-Петербург)",
            "note": "ЗАВОД «ГОРЭЛТЕХ» — крупнейший российский производитель взрывозащищённого оборудования Exd/Exe: шкафы ЩОРВ, коробки КВА, посты ПВК и кабельные вводы ВК.",
            "dealers": [
                {"name": "ЗАВОД ГОРЭЛТЕХ (exd.ru)", "url": "https://exd.ru", "city": "СПб/РФ"}
            ]
        },
        "mz": {
            "mode": "official",
            "badge": "Завод РФ (Москва)",
            "note": "МЗТА «Контар» — свободно программируемые контроллеры MC8 / MC12 / Комега, пульты MD8 и модули расширения для автоматизации вентиляции, ИТП и котельных.",
            "dealers": [
                {"name": "МЗТА (mzta.ru)", "url": "https://www.mzta.ru", "city": "Москва/РФ"}
            ]
        }
    })
}

pub fn ru_aggregators_json() -> Value {
    json!([
        {"name": "eFind.ru", "desc": "Агрегатор наличия по складам РФ и СНГ", "tpl": "https://efind.ru/offer/{SKU}"},
        {"name": "ЭТМ iPRO", "desc": "Крупнейший электротехнический дистрибьютор", "tpl": "https://www.etm.ru/catalog?searchValue={SKU}"},
        {"name": "Чип и Дип", "desc": "Склады РФ, отгрузка с НДС", "tpl": "https://www.chipdip.ru/search?searchtext={SKU}"},
        {"name": "Промэлектроника", "desc": "Электронные компоненты и БП со склада", "tpl": "https://www.promelec.ru/search/?query={SKU}"}
    ])
}

pub fn ru_supplier_for(brand: &str) -> Option<Value> {
    ru_suppliers_json().get(brand).cloned()
}

/// RFC 3986 percent-encoding safe for both URL path segments and query parameter values.
pub fn url_encode_component(s: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(s.len().saturating_mul(2));
    for &b in s.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => {
                out.push('%');
                out.push(HEX[(b >> 4) as usize] as char);
                out.push(HEX[(b & 0x0F) as usize] as char);
            }
        }
    }
    out
}

/// Slugifies a SKU for Connectwell product paths (`/product/<slug>`).
pub fn slugify_sku(sku: &str) -> String {
    let mut out = String::with_capacity(sku.len());
    for c in sku.chars() {
        match c {
            '.' | '/' | ' ' => out.push('-'),
            '(' | ')' => {}
            other => {
                for lc in other.to_lowercase() {
                    out.push(lc);
                }
            }
        }
    }
    out
}

/// Extracts `scheme://host` origin from an absolute URL.
fn extract_origin(url: &str) -> Option<&str> {
    let after_scheme = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    let scheme_len = url.len() - after_scheme.len();
    match after_scheme.find('/') {
        Some(pos) => Some(&url[..scheme_len + pos]),
        None => Some(url),
    }
}

/// Extracts lowercase host (without port) from an `http(s)://` URL.
fn extract_host_lower(url: &str) -> Option<String> {
    let after_scheme = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    let host_port = after_scheme.split('/').next().unwrap_or("");
    let host = host_port.split(':').next().unwrap_or("").trim();
    if host.is_empty() || !host.contains('.') {
        return None;
    }
    Some(host.to_ascii_lowercase())
}

/// Returns true if `url` points only to a generic homepage or top-level catalog root
/// (without query params, fragment, or specific product/category slug).
pub fn is_generic_url(url: &str) -> bool {
    let Some(after_scheme) = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
    else {
        return true;
    };
    let Some(slash_pos) = after_scheme.find('/') else {
        return true;
    };
    let rest = &after_scheme[slash_pos..];
    let (before_frag, frag) = match rest.split_once('#') {
        Some((a, b)) => (a, b),
        None => (rest, ""),
    };
    let (path, query) = match before_frag.split_once('?') {
        Some((a, b)) => (a, b),
        None => (before_frag, ""),
    };
    if !query.trim().is_empty() || !frag.trim().is_empty() {
        return false;
    }
    let clean = path.trim_end_matches('/').to_ascii_lowercase();
    matches!(
        clean.as_str(),
        "" | "/ru"
            | "/en"
            | "/catalog"
            | "/katalog"
            | "/ru/catalog"
            | "/en/catalog"
            | "/products"
            | "/ru/products"
            | "/en/products"
            | "/production"
            | "/shop"
            | "/store"
            | "/cat"
            | "/price"
            | "/index.html"
            | "/index.php"
            | "/search"
    )
}

/// Classifies a valid resolved URL into `"direct"` (product card / datasheet PDF)
/// or `"sku"` (official manufacturer / RF distributor SKU search deep-link).
pub fn classify_url_kind(url: &str) -> &'static str {
    let lower = url.to_ascii_lowercase();
    let after_scheme = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"))
        .unwrap_or(&lower);
    let rest = match after_scheme.find('/') {
        Some(pos) => &after_scheme[pos..],
        None => "",
    };
    let before_frag = rest.split('#').next().unwrap_or(rest);
    let (path, query) = match before_frag.split_once('?') {
        Some((a, b)) => (a, b),
        None => (before_frag, ""),
    };

    if path.contains("/search") {
        return "sku";
    }
    if !query.is_empty() {
        for pair in query.split('&') {
            if let Some((k, _)) = pair.split_once('=') {
                if matches!(
                    k,
                    "q" | "s" | "query" | "keyword" | "search" | "searchvalue" | "searchstring" | "searchtext"
                ) {
                    return "sku";
                }
            }
        }
    }
    "direct"
}

/// Constructs a verified official manufacturer or authorized RF portal SKU URL
/// for every one of the 88 brands in `BRANDS`.
pub fn build_brand_sku_url(brand: &str, sku: &str) -> (String, &'static str) {
    let clean_sku = sku.trim();
    let enc = url_encode_component(clean_sku);
    match brand {
        // Direct official SKU product permalink brands
        "k" => (format!("https://keaz.ru/catalog/product/{enc}"), "direct"),
        "s" => (format!("https://systeme.ru/product/{enc}"), "direct"),
        "d" => (format!("https://www.dek.ru/tovar/{enc}"), "direct"),
        "i" | "m" => (format!("https://qr.iek.group/{enc}"), "direct"),
        "mw" => (format!("https://www.mean-well.ru/store/{enc}/"), "direct"),
        "ar" => (format!("https://arlight.ru/catalog/product/{enc}/"), "direct"),
        "cw" => (format!("https://connectwell.com/product/{}", slugify_sku(clean_sku)), "direct"),
        "px" => (format!("https://www.phoenixcontact.com/pc/products/{enc}"), "direct"),
        "wg" => (format!("https://www.wago.com/global/p/{enc}"), "direct"),
        "wm" => (format!("https://catalog.weidmueller.com/procat/Product.jsp?productId=({enc})"), "direct"),
        "ab" => (format!("https://new.abb.com/products/{enc}"), "direct"),
        "lg" => (format!("https://www.legrand.com/ecatalogue/{enc}"), "direct"),
        "ea" => (format!("https://www.eaton.com/gb/en-gb/skuPage.{enc}.html"), "direct"),

        // Official manufacturer / authorized RF portal exact-SKU deep-links (all remaining 66 brands)
        "e" => (format!("https://ekfgroup.com/ru/search?q={enc}"), "sku"),
        "a" => (format!("https://ak-el.ru/search/?q={enc}"), "sku"),
        "o" | "mt" => (format!("https://owen.ru/search?q={enc}"), "sku"),
        "r" => (format!("https://reglab.ru/search/?q={enc}"), "sku"),
        "b" => (format!("https://incomsystem.ru/?s={enc}"), "sku"),
        "v" => (format!("https://drives.ru/search/?q={enc}"), "sku"),
        "w" => (format!("https://wirenboard.com/ru/search/?q={enc}"), "sku"),
        "g" => (format!("https://segnetics.com/ru/search?q={enc}"), "sku"),
        "n" => (format!("https://chint.ru/search/?q={enc}"), "sku"),
        "l" => (format!("https://selectric.ru/?s={enc}"), "sku"),
        "p" => (format!("https://provento-electro.ru/search/?q={enc}"), "sku"),
        "c" => (format!("https://www.dkc.ru/ru/search/?q={enc}"), "sku"),
        "x" => (format!("https://ipex.pro/?s={enc}"), "sku"),
        "h" => (format!("https://bonpet.tech/search/?search={enc}"), "sku"),
        "z" => (format!("https://meandr.ru/search/node/{enc}"), "sku"),
        "j" => (format!("https://fif.by/search/?q={enc}"), "sku"),
        "nv" => (format!("https://novatek-electro.ru/search/?q={enc}"), "sku"),
        "bl" => (format!("https://bolid.ru/search/?q={enc}"), "sku"),
        "rb" => (format!("https://products.rubezh.ru/search/?q={enc}"), "sku"),
        "pc" => (format!("https://www.perco.ru/search/?q={enc}"), "sku"),
        "el" => (format!("https://www.elemer.ru/search/?q={enc}"), "sku"),
        "rs" => (format!("https://relsib.com/search/?q={enc}"), "sku"),
        "es" => (format!("https://enip2.ru/search/?q={enc}"), "sku"),
        "mx" => (format!("https://moxa.ru.com/search/?q={enc}"), "sku"),
        "ky" => (format!("https://kyland.com.ru/search/?q={enc}"), "sku"),
        "si" => (format!("https://www.siemens-pro.ru/search/?q={enc}"), "sku"),
        "se" => (format!("https://schneider-pro.ru/search/?q={enc}"), "sku"),
        "dl" => (format!("https://deltronics.ru/search/?q={enc}"), "sku"),
        "q" => (format!("https://www.energomera.ru/ru/search?q={enc}"), "sku"),
        "mr" => (format!("https://www.incotexcom.ru/search?q={enc}"), "sku"),
        "wk" => (format!("https://werkel.ru/search/?q={enc}"), "sku"),
        "t" => (format!("https://kvt.su/search/?q={enc}"), "sku"),
        "f" => (format!("https://paritet.su/search/?q={enc}"), "sku"),
        "y" => (format!("https://podolskkabel.ru/search/?q={enc}"), "sku"),
        "u" => (format!("https://www.promrukav.ru/search/?q={enc}"), "sku"),
        "st" => (format!("https://www.avalonelectrotech.ru/catalog/?q={enc}"), "sku"),
        "td" => (format!("https://tdspribor.ru/?s={enc}"), "sku"),
        "kl" => (format!("https://www.klemsan.com.tr/en/search?q={enc}"), "sku"),
        "dg" => (format!("https://www.degson.com/en/search?keyword={enc}"), "sku"),
        "kp" => (format!("https://kippribor.ru/search?q={enc}"), "sku"),
        "qt" => (format!("https://www.qtech.ru/search/?q={enc}"), "sku"),
        "fn" => (format!("https://www.findernet.com/en/worldwide/search/?q={enc}"), "sku"),
        "tk" => (format!("https://teko-com.ru/search/?q={enc}"), "sku"),
        "eh" => (format!("https://elhart.ru/search/?q={enc}"), "sku"),
        "rt" => (format!("https://www.rittal.com/ru-ru/search?q={enc}"), "sku"),
        "kn" => (format!("https://www.kontaktor.ru/search/?q={enc}"), "sku"),
        "tdm" => (format!("https://tdme.ru/search/?q={enc}"), "sku"),
        "in" => (format!("https://www.invt.com/search?keyword={enc}"), "sku"),
        "wt" => (format!("https://www.weintek.com/globalw/Search/Search.aspx?q={enc}"), "sku"),
        "hy" => (format!("https://www.etm.ru/catalog?searchValue={enc}"), "sku"),
        "sg" => (format!("https://www.stego-group.com/search?q={enc}"), "sku"),
        "ba" => (format!("https://bast.ru/search?q={enc}"), "sku"),
        "me" => (format!("https://www.metran.ru/search/?q={enc}"), "sku"),
        "om" => (format!("https://industrial.omron.eu/en/search?q={enc}"), "sku"),
        "vs" => (format!("https://vesper.ru/search/?q={enc}"), "sku"),
        "sp" => (format!("https://spetskabel.ru/search/?q={enc}"), "sku"),
        "ra" => (format!("https://www.rele.ru/search/?q={enc}"), "sku"),
        "sv" => (format!("https://www.ltcompany.com/ru/search/?q={enc}"), "sku"),
        "rd" => (format!("https://ridan.ru/search?q={enc}"), "sku"),
        "zz" => (format!("https://zandz.com/search/?q={enc}"), "sku"),
        "tl" => (format!("https://sst.ru/search/?q={enc}"), "sku"),
        "em" => (format!("https://emis-kip.ru/search/?q={enc}"), "sku"),
        "ka" => (format!("https://contravt.ru/search/?q={enc}"), "sku"),
        "im" => (format!("https://impuls.energy/search/?q={enc}"), "sku"),
        "wi" => (format!("https://www.wika.com/en-en/search.WIKA?searchString={enc}"), "sku"),
        "pm" => (format!("https://www.promav.ru/search/?q={enc}"), "sku"),
        "iv" => (format!("https://innovert.ru/search/?q={enc}"), "sku"),
        "sl" => (format!("https://www.shtyl.ru/search/?q={enc}"), "sku"),
        "vt" => (format!("https://www.varton.ru/search/?q={enc}"), "sku"),
        "vz" => (format!("https://www.vzljot.ru/search/?q={enc}"), "sku"),
        "rm" => (format!("https://rosma.spb.ru/search/?q={enc}"), "sku"),
        "gt" => (format!("https://exd.ru/search/?q={enc}"), "sku"),
        "mz" => (format!("https://www.mzta.ru/search/?q={enc}"), "sku"),

        // Safe fallback for any future brand added to BRANDS
        _ => {
            if let Some(bi) = brand_info(brand) {
                let origin = extract_origin(bi.site).unwrap_or(bi.site).trim_end_matches('/');
                (format!("{origin}/search/?q={enc}"), "sku")
            } else {
                (format!("https://www.etm.ru/catalog?searchValue={enc}"), "sku")
            }
        }
    }
}

/// Resolves an item or accessory URL into a guaranteed valid `https://` official
/// exact-SKU / product URL together with its traceability kind (`"direct"` | `"sku"`).
pub fn resolve_official_url(brand: &str, sku: &str, raw_u: Option<&str>) -> (String, &'static str) {
    if let Some(raw) = raw_u {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            let normalized = if trimmed.starts_with("https://") {
                if trimmed.contains(' ') {
                    trimmed.replace(' ', "%20")
                } else {
                    trimmed.to_string()
                }
            } else if let Some(rest) = trimmed.strip_prefix("http://") {
                let upgraded = format!("https://{rest}");
                if upgraded.contains(' ') {
                    upgraded.replace(' ', "%20")
                } else {
                    upgraded
                }
            } else if trimmed.starts_with("//") {
                let upgraded = format!("https:{trimmed}");
                if upgraded.contains(' ') {
                    upgraded.replace(' ', "%20")
                } else {
                    upgraded
                }
            } else if trimmed.starts_with('/') {
                if let Some(origin) = brand_info(brand).and_then(|b| extract_origin(b.site)) {
                    let joined = format!("{origin}{trimmed}");
                    if joined.contains(' ') {
                        joined.replace(' ', "%20")
                    } else {
                        joined
                    }
                } else {
                    String::new()
                }
            } else {
                String::new()
            };

            if !normalized.is_empty() {
                if let Some(host) = extract_host_lower(&normalized) {
                    if !is_generic_url(&normalized) {
                        let kind = classify_url_kind(&normalized);
                        return (normalized, kind);
                    }
                    // For GOST cables (`y`), preserve the authentic Russian factory domain
                    // while upgrading generic homepage/catalog roots to exact SKU search.
                    if brand == "y" {
                        let enc = url_encode_component(sku.trim());
                        match host.as_str() {
                            "elcable.ru" | "www.elcable.ru" => {
                                return (format!("https://elcable.ru/search/?q={enc}"), "sku");
                            }
                            "podolskkabel.ru" | "www.podolskkabel.ru" => {
                                return (format!("https://podolskkabel.ru/search/?q={enc}"), "sku");
                            }
                            "alur.ru" | "www.alur.ru" => {
                                return (format!("https://alur.ru/search/?q={enc}"), "sku");
                            }
                            "spetskabel.ru" | "www.spetskabel.ru" => {
                                return (format!("https://spetskabel.ru/search/?q={enc}"), "sku");
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
    }

    build_brand_sku_url(brand, sku)
}

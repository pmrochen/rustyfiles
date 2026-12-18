//! lite: the few texts only lite has (the About page's credit to rustyfiles), in every language the app offers. They live here
//! and not in `i18n_en.rs` and `locales/*.json`, which come from upstream: a sync with upstream then never meets a conflict in
//! the translations. They are shown as they are, not through `t!()`, whose rename would make "rustyfiles" say "rustyfiles lite".

use crate::i18n::Lang;

/// One of lite's own texts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Text {
    /// The About page's section about the program lite is made from.
    BasedOn,
    /// The line under the link to rustyfiles.
    Credit,
    /// Under the switch of a role the full rustyfiles holds now (the Open/Save dialogs, the default file manager): the switch takes
    /// it over (docs/lite/inventory.md, rule 11).
    HeldByFull,
}

impl Text {
    #[cfg(test)]
    pub const ALL: [Text; 3] = [Text::BasedOn, Text::Credit, Text::HeldByFull];

    fn table(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Text::BasedOn => BASED_ON,
            Text::Credit => CREDIT,
            Text::HeldByFull => HELD_BY_FULL,
        }
    }
}

/// `text` in the active language; English when the language has none.
pub fn text(text: Text) -> &'static str {
    in_lang(text, crate::i18n::active())
}

fn in_lang(text: Text, lang: Lang) -> &'static str {
    let code = lang.resolve().code();
    let find = |c: &str| text.table().iter().find(|(k, _)| k.eq_ignore_ascii_case(c)).map(|(_, v)| *v);
    find(code).or_else(|| find("en")).unwrap_or("")
}

const BASED_ON: &[(&str, &str)] = &[
    ("tr", "rustyfiles temelli"),
    ("en", "Based on rustyfiles"),
    ("af", "Gebaseer op rustyfiles"),
    ("ar", "مبني على rustyfiles"),
    ("be-BY", "Заснавана на rustyfiles"),
    ("bg", "Базирано на rustyfiles"),
    ("ca", "Basat en rustyfiles"),
    ("cs-CZ", "Založeno na rustyfiles"),
    ("da", "Bygget på rustyfiles"),
    ("de-DE", "Basiert auf rustyfiles"),
    ("el", "Βασισμένο στο rustyfiles"),
    ("en-GB", "Based on rustyfiles"),
    ("es-419", "Basado en rustyfiles"),
    ("es-ES", "Basado en rustyfiles"),
    ("fa-IR", "بر پایه rustyfiles"),
    ("fi-FI", "Perustuu rustyfilesiin"),
    ("fil-PH", "Batay sa rustyfiles"),
    ("fr-FR", "Basé sur rustyfiles"),
    ("he-IL", "מבוסס על rustyfiles"),
    ("hi-IN", "rustyfiles पर आधारित"),
    ("hr-HR", "Temeljeno na rustyfiles"),
    ("hu-HU", "A rustyfiles alapján"),
    ("hy-AM", "Հիմնված է rustyfiles-ի վրա"),
    ("id-ID", "Berbasis rustyfiles"),
    ("it-IT", "Basato su rustyfiles"),
    ("ja-JP", "rustyfiles をもとに"),
    ("ka", "rustyfiles-ზე დაფუძნებული"),
    ("km-KH", "ផ្អែកលើ rustyfiles"),
    ("ko-KR", "rustyfiles 기반"),
    ("lt-LT", "Sukurta rustyfiles pagrindu"),
    ("lv-LV", "Balstīts uz rustyfiles"),
    ("ms-MY", "Berasaskan rustyfiles"),
    ("nb-NO", "Bygget på rustyfiles"),
    ("nl-NL", "Gebaseerd op rustyfiles"),
    ("pl-PL", "Na podstawie rustyfiles"),
    ("pt-BR", "Baseado no rustyfiles"),
    ("pt-PT", "Baseado no rustyfiles"),
    ("ro-RO", "Bazat pe rustyfiles"),
    ("ru-RU", "На основе rustyfiles"),
    ("sk-SK", "Založené na rustyfiles"),
    ("sq-AL", "Bazuar në rustyfiles"),
    ("sr-Cyrl", "Заснован на rustyfiles"),
    ("sv-SE", "Bygger på rustyfiles"),
    ("ta", "rustyfiles அடிப்படையில்"),
    ("th-TH", "พัฒนาต่อจาก rustyfiles"),
    ("uk-UA", "На основі rustyfiles"),
    ("vi", "Dựa trên rustyfiles"),
    ("zh-Hans", "基于 rustyfiles"),
    ("zh-Hant", "以 rustyfiles 為基礎"),
];

const CREDIT: &[(&str, &str)] = &[
    ("tr", "rustyfiles lite, Özer Güzel ve katkıda bulunanların MIT lisansıyla geliştirdiği rustyfiles'tan yapılmıştır."),
    ("en", "rustyfiles lite is built from rustyfiles, by Özer Güzel and its contributors, under the MIT license."),
    ("af", "rustyfiles lite is gebou op rustyfiles, deur Özer Güzel en sy bydraers, onder die MIT-lisensie."),
    ("ar", "rustyfiles lite مبني على rustyfiles من تطوير Özer Güzel والمساهمين فيه، بموجب ترخيص MIT."),
    ("be-BY", "rustyfiles lite зроблены на аснове rustyfiles, аўтары якога — Özer Güzel і ўдзельнікі праекта, па ліцэнзіі MIT."),
    ("bg", "rustyfiles lite е изграден върху rustyfiles на Özer Güzel и неговите сътрудници, под лиценза MIT."),
    ("ca", "rustyfiles lite està fet a partir de rustyfiles, d'Özer Güzel i els seus col·laboradors, sota la llicència MIT."),
    ("cs-CZ", "rustyfiles lite vychází z rustyfiles, jehož autory jsou Özer Güzel a přispěvatelé, pod licencí MIT."),
    ("da", "rustyfiles lite er bygget på rustyfiles af Özer Güzel og bidragydere under MIT-licensen."),
    ("de-DE", "rustyfiles lite basiert auf rustyfiles von Özer Güzel und Mitwirkenden, unter der MIT-Lizenz."),
    ("el", "Το rustyfiles lite βασίζεται στο rustyfiles του Özer Güzel και των συνεισφερόντων, με άδεια MIT."),
    ("en-GB", "rustyfiles lite is built from rustyfiles, by Özer Güzel and its contributors, under the MIT licence."),
    ("es-419", "rustyfiles lite está hecho a partir de rustyfiles, de Özer Güzel y sus colaboradores, bajo la licencia MIT."),
    ("es-ES", "rustyfiles lite está hecho a partir de rustyfiles, de Özer Güzel y sus colaboradores, bajo la licencia MIT."),
    ("fa-IR", "rustyfiles lite بر پایه rustyfiles ساخته شده است، اثر Özer Güzel و مشارکت‌کنندگان، با مجوز MIT."),
    ("fi-FI", "rustyfiles lite perustuu rustyfilesiin, jonka tekijät ovat Özer Güzel ja muut kehittäjät, MIT-lisenssillä."),
    ("fil-PH", "Ang rustyfiles lite ay ginawa mula sa rustyfiles nina Özer Güzel at mga kontributor nito, sa ilalim ng lisensiyang MIT."),
    ("fr-FR", "rustyfiles lite est construit à partir de rustyfiles, d'Özer Güzel et de ses contributeurs, sous licence MIT."),
    ("he-IL", "rustyfiles lite בנוי על rustyfiles מאת Özer Güzel והתורמים, ברישיון MIT."),
    ("hi-IN", "rustyfiles lite, Özer Güzel और योगदानकर्ताओं के rustyfiles से MIT लाइसेंस के तहत बनाया गया है।"),
    ("hr-HR", "rustyfiles lite izgrađen je na temelju rustyfilesa, čiji su autori Özer Güzel i suradnici, pod licencom MIT."),
    ("hu-HU", "A rustyfiles lite a rustyfiles alapján készült, amelyet Özer Güzel és közreműködői fejlesztenek, MIT-licenc alatt."),
    ("hy-AM", "rustyfiles lite-ը ստեղծված է rustyfiles-ի հիման վրա, որի հեղինակներն են Özer Güzel-ը և մասնակիցները, MIT լիցենզիայով։"),
    ("id-ID", "rustyfiles lite dibuat dari rustyfiles karya Özer Güzel dan para kontributornya, di bawah lisensi MIT."),
    ("it-IT", "rustyfiles lite è costruito a partire da rustyfiles, di Özer Güzel e dei suoi contributori, con licenza MIT."),
    ("ja-JP", "rustyfiles lite は、Özer Güzel と貢献者による rustyfiles（MIT ライセンス）をもとに作られています。"),
    ("ka", "rustyfiles lite შექმნილია rustyfiles-ის საფუძველზე, რომლის ავტორები არიან Özer Güzel და მონაწილეები, MIT ლიცენზიით."),
    ("km-KH", "rustyfiles lite ត្រូវបានបង្កើតចេញពី rustyfiles របស់ Özer Güzel និងអ្នករួមចំណែក ក្រោមអាជ្ញាប័ណ្ណ MIT។"),
    ("ko-KR", "rustyfiles lite는 Özer Güzel과 기여자들이 만든 rustyfiles(MIT 라이선스)를 바탕으로 만들어졌습니다."),
    ("lt-LT", "rustyfiles lite sukurta rustyfiles pagrindu; rustyfiles autoriai – Özer Güzel ir bendraautoriai, MIT licencija."),
    ("lv-LV", "rustyfiles lite ir veidots uz rustyfiles bāzes, kura autori ir Özer Güzel un līdzautori, ar MIT licenci."),
    ("ms-MY", "rustyfiles lite dibina daripada rustyfiles oleh Özer Güzel dan para penyumbangnya, di bawah lesen MIT."),
    ("nb-NO", "rustyfiles lite er bygget på rustyfiles av Özer Güzel og bidragsytere, under MIT-lisensen."),
    ("nl-NL", "rustyfiles lite is gemaakt op basis van rustyfiles van Özer Güzel en bijdragers, onder de MIT-licentie."),
    ("pl-PL", "rustyfiles lite powstał na bazie rustyfiles, którego autorami są Özer Güzel i współtwórcy, na licencji MIT."),
    ("pt-BR", "O rustyfiles lite é feito a partir do rustyfiles, de Özer Güzel e colaboradores, sob a licença MIT."),
    ("pt-PT", "O rustyfiles lite é feito a partir do rustyfiles, de Özer Güzel e colaboradores, sob a licença MIT."),
    ("ro-RO", "rustyfiles lite este construit pe baza rustyfiles, de Özer Güzel și contribuitorii săi, sub licența MIT."),
    ("ru-RU", "rustyfiles lite сделан на основе rustyfiles, авторы которого — Özer Güzel и участники проекта, по лицензии MIT."),
    ("sk-SK", "rustyfiles lite vychádza z rustyfiles, ktorého autormi sú Özer Güzel a prispievatelia, pod licenciou MIT."),
    ("sq-AL", "rustyfiles lite është ndërtuar mbi rustyfiles, nga Özer Güzel dhe kontribuesit, me licencën MIT."),
    ("sr-Cyrl", "rustyfiles lite је направљен на основу rustyfiles, чији су аутори Özer Güzel и сарадници, под MIT лиценцом."),
    ("sv-SE", "rustyfiles lite bygger på rustyfiles av Özer Güzel och bidragsgivare, under MIT-licensen."),
    ("ta", "rustyfiles lite, Özer Güzel மற்றும் பங்களிப்பாளர்களின் rustyfiles-இலிருந்து MIT உரிமத்தின் கீழ் உருவாக்கப்பட்டது."),
    ("th-TH", "rustyfiles lite สร้างจาก rustyfiles ของ Özer Güzel และผู้ร่วมพัฒนา ภายใต้สัญญาอนุญาต MIT"),
    ("uk-UA", "rustyfiles lite створено на основі rustyfiles, авторами якого є Özer Güzel та учасники проєкту, за ліцензією MIT."),
    ("vi", "rustyfiles lite được xây dựng từ rustyfiles của Özer Güzel và những người đóng góp, theo giấy phép MIT."),
    ("zh-Hans", "rustyfiles lite 基于 Özer Güzel 及贡献者开发的 rustyfiles 构建，采用 MIT 许可证。"),
    ("zh-Hant", "rustyfiles lite 以 Özer Güzel 及貢獻者開發的 rustyfiles 為基礎打造，採用 MIT 授權。"),
];

const HELD_BY_FULL: &[(&str, &str)] = &[
    ("tr", "Şu an rustyfiles'ta. Buradan açınca rustyfiles lite'a geçer."),
    ("en", "rustyfiles has this now. Turn it on here to move it to rustyfiles lite."),
    ("af", "rustyfiles het dit nou. Skakel dit hier aan om dit na rustyfiles lite te skuif."),
    ("ar", "هذا لدى rustyfiles الآن. فعّله هنا لنقله إلى rustyfiles lite."),
    ("be-BY", "Зараз гэта ў rustyfiles. Уключыце тут, каб перанесці ў rustyfiles lite."),
    ("bg", "В момента това е в rustyfiles. Включете го тук, за да го преместите в rustyfiles lite."),
    ("ca", "Ara ho té rustyfiles. Activa-ho aquí per passar-ho a rustyfiles lite."),
    ("cs-CZ", "Teď to má rustyfiles. Zapnutím zde to přesunete do rustyfiles lite."),
    ("da", "rustyfiles har dette nu. Slå det til her for at flytte det til rustyfiles lite."),
    ("de-DE", "Das hat gerade rustyfiles. Hier einschalten, um es zu rustyfiles lite zu holen."),
    ("el", "Αυτό το έχει τώρα το rustyfiles. Ενεργοποιήστε το εδώ για να περάσει στο rustyfiles lite."),
    ("en-GB", "rustyfiles has this now. Turn it on here to move it to rustyfiles lite."),
    ("es-419", "Ahora lo tiene rustyfiles. Actívalo aquí para pasarlo a rustyfiles lite."),
    ("es-ES", "Ahora lo tiene rustyfiles. Actívalo aquí para pasarlo a rustyfiles lite."),
    ("fa-IR", "اکنون این در اختیار rustyfiles است. برای انتقال به rustyfiles lite آن را اینجا روشن کنید."),
    ("fi-FI", "Tämä on nyt rustyfilesillä. Ota se käyttöön tässä siirtääksesi sen rustyfiles liteen."),
    ("fil-PH", "Nasa rustyfiles ito ngayon. I-on ito rito para ilipat sa rustyfiles lite."),
    ("fr-FR", "rustyfiles l'utilise actuellement. Activez-le ici pour le passer à rustyfiles lite."),
    ("he-IL", "כרגע זה אצל rustyfiles. הפעילו כאן כדי להעביר ל-rustyfiles lite."),
    ("hi-IN", "अभी यह rustyfiles के पास है। इसे rustyfiles lite में लाने के लिए यहाँ चालू करें।"),
    ("hr-HR", "Ovo sada koristi rustyfiles. Uključite ovdje da biste ga prebacili na rustyfiles lite."),
    ("hu-HU", "Ez most a rustyfiles-nál van. Kapcsolja be itt, hogy a rustyfiles lite vegye át."),
    ("hy-AM", "Հիմա սա rustyfiles-ի մոտ է։ Միացրեք այստեղ՝ rustyfiles lite տեղափոխելու համար։"),
    ("id-ID", "Saat ini dipegang rustyfiles. Aktifkan di sini untuk memindahkannya ke rustyfiles lite."),
    ("it-IT", "Ora lo usa rustyfiles. Attivalo qui per passarlo a rustyfiles lite."),
    ("ja-JP", "現在は rustyfiles が使用しています。ここでオンにすると rustyfiles lite に切り替わります。"),
    ("ka", "ახლა ეს rustyfiles-თანაა. ჩართეთ აქ, რომ rustyfiles lite-ზე გადავიდეს."),
    ("km-KH", "ឥឡូវនេះ rustyfiles កំពុងប្រើវា។ បើកវានៅទីនេះ ដើម្បីផ្ទេរទៅ rustyfiles lite។"),
    ("ko-KR", "지금은 rustyfiles가 사용 중입니다. 여기서 켜면 rustyfiles lite로 옮겨집니다."),
    ("lt-LT", "Dabar tai naudoja rustyfiles. Įjunkite čia, kad perkeltumėte į rustyfiles lite."),
    ("lv-LV", "Pašlaik to izmanto rustyfiles. Ieslēdziet šeit, lai to pārceltu uz rustyfiles lite."),
    ("ms-MY", "Kini ia dipegang oleh rustyfiles. Hidupkan di sini untuk memindahkannya ke rustyfiles lite."),
    ("nb-NO", "rustyfiles har dette nå. Slå det på her for å flytte det til rustyfiles lite."),
    ("nl-NL", "rustyfiles gebruikt dit nu. Zet het hier aan om het naar rustyfiles lite te verplaatsen."),
    ("pl-PL", "Teraz obsługuje to rustyfiles. Włącz tutaj, aby przenieść to do rustyfiles lite."),
    ("pt-BR", "Agora isso está com o rustyfiles. Ative aqui para passar para o rustyfiles lite."),
    ("pt-PT", "Neste momento isto está com o rustyfiles. Ative aqui para passar para o rustyfiles lite."),
    ("ro-RO", "Acum acest lucru este la rustyfiles. Activați aici pentru a-l muta în rustyfiles lite."),
    ("ru-RU", "Сейчас это у rustyfiles. Включите здесь, чтобы перенести в rustyfiles lite."),
    ("sk-SK", "Teraz to má rustyfiles. Zapnutím tu to presuniete do rustyfiles lite."),
    ("sq-AL", "Tani këtë e ka rustyfiles. Aktivizojeni këtu për ta kaluar te rustyfiles lite."),
    ("sr-Cyrl", "Ово сада користи rustyfiles. Укључите овде да бисте га пребацили на rustyfiles lite."),
    ("sv-SE", "rustyfiles har detta nu. Slå på det här för att flytta det till rustyfiles lite."),
    ("ta", "இப்போது இது rustyfiles இடம் உள்ளது. rustyfiles lite-க்கு மாற்ற இங்கே இயக்கவும்."),
    ("th-TH", "ขณะนี้ rustyfiles ใช้งานส่วนนี้อยู่ เปิดที่นี่เพื่อย้ายไปยัง rustyfiles lite"),
    ("uk-UA", "Зараз це в rustyfiles. Увімкніть тут, щоб перенести в rustyfiles lite."),
    ("vi", "Hiện rustyfiles đang giữ mục này. Bật ở đây để chuyển sang rustyfiles lite."),
    ("zh-Hans", "目前由 rustyfiles 使用。在此开启即可改由 rustyfiles lite 使用。"),
    ("zh-Hant", "目前由 rustyfiles 使用。在此開啟即可改由 rustyfiles lite 使用。"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::LOCALES;

    #[test]
    fn every_language_has_every_text_and_names_both_programs() {
        let mut langs = vec![Lang::Tr, Lang::En];
        langs.extend((0..LOCALES.len() as u16).map(Lang::Other));
        for t in Text::ALL {
            for &lang in &langs {
                let code = lang.code();
                let found = t.table().iter().find(|(k, _)| *k == code);
                assert!(found.is_some(), "{t:?} has no text for {code}");
                assert!(in_lang(t, lang).contains("rustyfiles"), "{t:?} in {code}");
            }
            assert!(text_of(t, "en").contains("rustyfiles"));
            // (no language the app does not have)
            for (k, _) in t.table() {
                assert!(langs.iter().any(|l| l.code() == *k), "{t:?}: {k} is no language of the app");
            }
        }
        assert!(in_lang(Text::Credit, Lang::Tr).contains("Özer Güzel"));
    }

    fn text_of(t: Text, code: &str) -> &'static str {
        t.table().iter().find(|(k, _)| *k == code).map(|(_, v)| *v).unwrap()
    }
}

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
}

impl Text {
    #[cfg(test)]
    pub const ALL: [Text; 2] = [Text::BasedOn, Text::Credit];

    fn table(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Text::BasedOn => BASED_ON,
            Text::Credit => CREDIT,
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

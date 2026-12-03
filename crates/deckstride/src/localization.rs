//! Interface catalogs; worker diagnostics remain in their original language.
//!
//! Built-in translations are embedded `i18n/<locale>.json` files in the language-pack
//! catalog format (English source text to translated text), parsed once on first use.
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    #[default]
    System,
    En,
    Fr,
    Es,
    Ja,
    ZhCn,
    De,
    PtBr,
}
impl Language {
    pub const ALL: [Self; 8] = [
        Self::System,
        Self::En,
        Self::Fr,
        Self::Es,
        Self::Ja,
        Self::ZhCn,
        Self::De,
        Self::PtBr,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::System => "System language",
            Self::En => "English",
            Self::Fr => "Français",
            Self::Es => "Español",
            Self::Ja => "Japanese",
            Self::ZhCn => "Chinese (Simplified)",
            Self::De => "Deutsch",
            Self::PtBr => "Português (Brasil)",
        }
    }
    pub fn french(self) -> bool {
        self.resolved() == ResolvedLanguage::Fr
    }
    fn resolved(self) -> ResolvedLanguage {
        match self {
            Self::System => system_language(),
            Self::En => ResolvedLanguage::En,
            Self::Fr => ResolvedLanguage::Fr,
            Self::Es => ResolvedLanguage::Es,
            Self::Ja => ResolvedLanguage::Ja,
            Self::ZhCn => ResolvedLanguage::ZhCn,
            Self::De => ResolvedLanguage::De,
            Self::PtBr => ResolvedLanguage::PtBr,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum ResolvedLanguage {
    En,
    Fr,
    Es,
    Ja,
    ZhCn,
    De,
    PtBr,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ActiveLanguage {
    builtin: ResolvedLanguage,
    pack: Option<String>,
}

fn language_id() -> egui::Id {
    egui::Id::new("deckstride-language")
}

fn resolve_system_locale(locale: Option<&str>) -> ResolvedLanguage {
    let locale = locale
        .unwrap_or("")
        .split('.')
        .next()
        .unwrap_or("")
        .replace('_', "-")
        .to_ascii_lowercase();
    let parts: Vec<_> = locale.split('-').collect();
    match parts.first().copied().unwrap_or("") {
        "fr" => ResolvedLanguage::Fr,
        "es" => ResolvedLanguage::Es,
        "ja" => ResolvedLanguage::Ja,
        "de" => ResolvedLanguage::De,
        "pt" if parts.contains(&"br") => ResolvedLanguage::PtBr,
        // Do not silently substitute Simplified Chinese for Traditional Chinese.
        "zh" if !parts
            .iter()
            .any(|part| matches!(*part, "hant" | "tw" | "hk" | "mo")) =>
        {
            ResolvedLanguage::ZhCn
        }
        _ => ResolvedLanguage::En,
    }
}

fn system_language() -> ResolvedLanguage {
    static LANGUAGE: std::sync::OnceLock<ResolvedLanguage> = std::sync::OnceLock::new();
    *LANGUAGE.get_or_init(|| resolve_system_locale(sys_locale::get_locale().as_deref()))
}

pub fn apply(ctx: &egui::Context, language: &Language) {
    apply_selected(ctx, language, None);
}

pub fn apply_selected(ctx: &egui::Context, language: &Language, pack: Option<&str>) {
    let resolved = language.resolved();
    let active = ActiveLanguage {
        builtin: resolved,
        pack: pack.map(str::to_owned),
    };
    let previous = ctx.data(|data| data.get_temp::<ActiveLanguage>(language_id()));
    if previous.as_ref() == Some(&active) {
        return;
    }
    if pack.is_none() && matches!(resolved, ResolvedLanguage::Ja | ResolvedLanguage::ZhCn) {
        ctx.set_fonts(cjk_fonts(resolved));
    } else if previous.is_some_and(|language| {
        language.pack.is_none()
            && matches!(
                language.builtin,
                ResolvedLanguage::Ja | ResolvedLanguage::ZhCn
            )
    }) {
        ctx.set_fonts(egui::FontDefinitions::default());
    }
    ctx.data_mut(|data| data.insert_temp(language_id(), active));
}

fn cjk_fonts(language: ResolvedLanguage) -> egui::FontDefinitions {
    use egui::{FontData, FontFamily};
    let mut fonts = egui::FontDefinitions::default();
    let mut data = FontData::from_static(include_bytes!("../assets/fonts/NotoSansCJK-Regular.ttc"));
    data.index = if language == ResolvedLanguage::ZhCn {
        2
    } else {
        0
    };
    fonts.font_data.insert("noto-cjk".into(), data.into());
    for family in [FontFamily::Proportional, FontFamily::Monospace] {
        fonts
            .families
            .get_mut(&family)
            .expect("default font family")
            .insert(0, "noto-cjk".into());
    }
    fonts
}

pub fn tr<'a>(ctx: &egui::Context, text: &'a str) -> &'a str {
    let active = ctx
        .data(|data| data.get_temp::<ActiveLanguage>(language_id()))
        .unwrap_or(ActiveLanguage {
            builtin: ResolvedLanguage::En,
            pack: None,
        });
    if let Some(locale) = active.pack
        && let Some(translated) = crate::packs::translation(&locale, text)
    {
        return translated;
    }
    builtin_catalog(active.builtin)
        .and_then(|catalog| catalog.get(text))
        .map_or(text, String::as_str)
}

/// Embedded built-in catalogs by language; English is the source text itself.
const CATALOGS: [(ResolvedLanguage, &str); 6] = [
    (ResolvedLanguage::Fr, include_str!("../i18n/fr.json")),
    (ResolvedLanguage::Es, include_str!("../i18n/es.json")),
    (ResolvedLanguage::Ja, include_str!("../i18n/ja.json")),
    (ResolvedLanguage::ZhCn, include_str!("../i18n/zh-CN.json")),
    (ResolvedLanguage::De, include_str!("../i18n/de.json")),
    (ResolvedLanguage::PtBr, include_str!("../i18n/pt-BR.json")),
];
type Catalog = std::collections::HashMap<String, String>;

fn builtin_catalog(language: ResolvedLanguage) -> Option<&'static Catalog> {
    static PARSED: std::sync::LazyLock<Vec<(ResolvedLanguage, Catalog)>> =
        std::sync::LazyLock::new(|| {
            CATALOGS
                .iter()
                .map(|(language, json)| {
                    // Validated by tests; a broken build-time file is a programming error.
                    (
                        *language,
                        serde_json::from_str(json).expect("built-in catalog"),
                    )
                })
                .collect()
        });
    PARSED
        .iter()
        .find_map(|(id, catalog)| (*id == language).then_some(catalog))
}

pub fn display_revert_countdown(ctx: &egui::Context, seconds: u64) -> String {
    match ctx
        .data(|data| data.get_temp::<ActiveLanguage>(language_id()))
        .map(|active| active.builtin)
        .unwrap_or(ResolvedLanguage::En)
    {
        ResolvedLanguage::Fr => {
            format!("Retour automatique dans {seconds} s. Échap pour annuler.")
        }
        ResolvedLanguage::Es => {
            format!("Se revertirá automáticamente en {seconds} s. Escape para revertir.")
        }
        ResolvedLanguage::Ja => {
            format!("{seconds}秒後に自動的に元に戻ります。Escapeキーで戻します。")
        }
        ResolvedLanguage::ZhCn => {
            format!("将在 {seconds} 秒后自动还原。按 Escape 立即还原。")
        }
        ResolvedLanguage::De => {
            format!("Automatische Rückkehr in {seconds} s. Escape zum Zurücksetzen.")
        }
        ResolvedLanguage::PtBr => {
            format!("Reversão automática em {seconds} s. Escape para reverter.")
        }
        ResolvedLanguage::En => {
            format!("Automatically reverts in {seconds} seconds. Escape to revert.")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_locales_resolve_supported_languages_without_misclassifying_scripts() {
        for (locale, expected) in [
            ("fr_CA.UTF-8", ResolvedLanguage::Fr),
            ("es-MX", ResolvedLanguage::Es),
            ("ja_JP", ResolvedLanguage::Ja),
            ("zh_CN.UTF-8", ResolvedLanguage::ZhCn),
            ("zh-Hans-SG", ResolvedLanguage::ZhCn),
            ("de-DE", ResolvedLanguage::De),
            ("pt-BR", ResolvedLanguage::PtBr),
            ("zh-TW", ResolvedLanguage::En),
            ("zh-Hant", ResolvedLanguage::En),
            ("pt-PT", ResolvedLanguage::En),
            ("C", ResolvedLanguage::En),
        ] {
            assert_eq!(resolve_system_locale(Some(locale)), expected, "{locale}");
        }
    }

    #[test]
    fn catalogs_translate_core_presenter_controls_and_fall_back_to_english() {
        let ctx = egui::Context::default();
        for (language, expected, autoplay) in [
            (Language::Fr, "Écrans", "Lecture automatique"),
            (Language::Es, "Pantallas", "Reproducción automática"),
            (Language::Ja, "ディスプレイ", "自動再生"),
            (Language::ZhCn, "显示器", "自动播放"),
            (Language::De, "Bildschirme", "Automatische Wiedergabe"),
            (Language::PtBr, "Telas", "Reprodução automática"),
        ] {
            apply(&ctx, &language);
            assert_eq!(tr(&ctx, "Displays"), expected);
            assert_eq!(tr(&ctx, "Autoplay"), autoplay);
            assert_eq!(
                tr(&ctx, "untranslated diagnostic"),
                "untranslated diagnostic"
            );
        }
    }

    #[test]
    fn built_in_catalogs_follow_the_language_pack_rules() {
        for (language, json) in CATALOGS {
            let catalog: std::collections::BTreeMap<String, String> =
                serde_json::from_str(json).unwrap();
            assert!(!catalog.is_empty() && catalog.len() <= 4096, "{language:?}");
            for (source, translated) in &catalog {
                assert!(
                    crate::packs::valid_message(source, translated),
                    "{language:?}: {source}"
                );
            }
            assert!(builtin_catalog(language).is_some());
        }
        assert!(builtin_catalog(ResolvedLanguage::En).is_none());
    }

    #[test]
    fn embedded_cjk_faces_render_selected_interface_scripts() {
        let ctx = egui::Context::default();
        for (language, sample) in [
            (Language::Ja, "日本語スライド"),
            (Language::ZhCn, "简体中文幻灯片"),
        ] {
            apply(&ctx, &language);
            let _ = ctx.run_ui(egui::RawInput::default(), |ui| {
                ui.fonts_mut(|fonts| {
                    let galley = fonts.layout_no_wrap(
                        sample.into(),
                        egui::FontId::proportional(18.0),
                        egui::Color32::WHITE,
                    );
                    assert_eq!(galley.text(), sample);
                    assert!(
                        galley.rows[0]
                            .glyphs
                            .iter()
                            .all(|glyph| !glyph.uv_rect.is_nothing()),
                        "missing glyph in {language:?}"
                    );
                });
            });
        }
    }
}

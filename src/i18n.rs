use std::collections::HashMap;

const EN: &str = include_str!("../i18n/en.json");
const ZH_CN: &str = include_str!("../i18n/zh-CN.json");
const ZH_TW: &str = include_str!("../i18n/zh-TW.json");

pub type Lang = HashMap<String, String>;

/// Load language map for the given language code.
/// Falls back to English for unknown codes.
pub fn load_lang(code: &str) -> Lang {
    let src = match code {
        "zh-CN" => ZH_CN,
        "zh-TW" => ZH_TW,
        _ => EN,
    };
    serde_json::from_str(src).unwrap_or_default()
}

/// Translate a key, falling back to the key itself if not found.
pub fn t<'a>(lang: &'a Lang, key: &'a str) -> &'a str {
    lang.get(key).map(|s| s.as_str()).unwrap_or(key)
}

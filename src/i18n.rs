//! The languages the CRM speaks (PHP `App\Support\Locales`). Strings are keyed by their English text in
//! `lang/<locale>.json`; English needs no file. The request's locale lives in the context, so `t()` works anywhere
//! a request, job or command runs.

use std::collections::HashMap;
use std::sync::LazyLock;

use laravel::context;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::models::User;

/// Each locale's own name for itself, as the language picker shows it.
pub const SUPPORTED: [(&str, &str); 3] = [("en", "English"), ("ms", "Bahasa Melayu"), ("zh_CN", "简体中文")];

const CONTEXT_KEY: &str = "locale";

static DICTIONARIES: LazyLock<HashMap<&'static str, HashMap<String, String>>> = LazyLock::new(|| {
    [
        ("ms", include_str!("../lang/ms.json")),
        ("zh_CN", include_str!("../lang/zh_CN.json")),
    ]
    .into_iter()
    .map(|(locale, json)| (locale, serde_json::from_str(json).expect("lang file is valid JSON")))
    .collect()
});

pub fn is_supported(locale: &str) -> bool {
    SUPPORTED.iter().any(|(code, _)| *code == locale)
}

/// The JSON translations for a locale (empty for English: keys are the English text).
pub fn translations(locale: &str) -> HashMap<String, String> {
    DICTIONARIES.get(locale).cloned().unwrap_or_default()
}

/// Changes whenever the locale or its file changes, so browsers refetch the dictionary.
pub fn version(locale: &str) -> String {
    let size = DICTIONARIES.get(locale).map_or(0, HashMap::len);
    format!("translations-{locale}-{size}-{}", env!("CARGO_PKG_VERSION"))
}

pub fn current() -> String {
    context::get_hidden::<String>(CONTEXT_KEY).unwrap_or_else(|| "en".to_owned())
}

pub fn set_current(locale: &str) {
    context::add_hidden(CONTEXT_KEY, locale.to_owned());
}

/// The text in the current language (PHP `__()`).
pub fn t(key: &str) -> String {
    translate(&current(), key)
}

/// The text in the current language with `:placeholders` filled in: `tr("Delete :name?", &[("name", "Acme")])`.
pub fn tr(key: &str, replace: &[(&str, &str)]) -> String {
    let mut text = t(key);
    let mut pairs = replace.to_vec();
    // Longest names first, so :name doesn't eat part of :names...
    pairs.sort_by_key(|(name, _)| std::cmp::Reverse(name.len()));
    for (name, value) in pairs {
        text = text.replace(&format!(":{name}"), value);
    }
    text
}

pub fn translate(locale: &str, key: &str) -> String {
    DICTIONARIES
        .get(locale)
        .and_then(|dictionary| dictionary.get(key))
        .filter(|text| !text.is_empty())
        .cloned()
        .unwrap_or_else(|| key.to_owned())
}

/// The user's language, else the `locale` cookie, else the browser's preference.
pub fn resolve(user: Option<&User>, cookie: Option<&str>, accept_language: Option<&str>) -> String {
    let preferred = accept_language
        .into_iter()
        .flat_map(|header| header.split(','))
        .find_map(|part| {
            let tag = part.split(';').next()?.trim().replace('-', "_");
            let language = tag.split('_').next().unwrap_or_default().to_owned();
            [tag.as_str(), language.as_str()]
                .into_iter()
                .find(|code| is_supported(code))
                .map(str::to_owned)
                .or_else(|| (language == "zh").then(|| "zh_CN".to_owned()))
        });

    user.and_then(|user| user.locale.clone())
        .or_else(|| cookie.map(str::to_owned))
        .filter(|locale| is_supported(locale))
        .or(preferred)
        .unwrap_or_else(|| "en".to_owned())
}

#[middleware]
pub async fn set_locale(request: Request, next: Next) -> laravel::Result<Response> {
    let user: Option<User> = request.user().await?;
    let locale = resolve(
        user.as_ref(),
        request.cookie("locale").as_deref(),
        request.header("accept-language"),
    );
    set_current(&locale);

    Ok(next.run(request).await)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_browser_preference_picks_a_supported_locale() {
        assert_eq!(resolve(None, None, Some("ms-MY,en;q=0.8")), "ms");
        assert_eq!(resolve(None, None, Some("zh-TW,zh;q=0.9")), "zh_CN");
        assert_eq!(resolve(None, None, Some("fr-FR")), "en");
        assert_eq!(resolve(None, Some("zh_CN"), Some("ms")), "zh_CN");
        assert_eq!(resolve(None, Some("xx"), None), "en");
    }

    #[test]
    fn translations_fall_back_to_the_english_key() {
        assert_eq!(translate("en", "Log in"), "Log in");
        assert_ne!(translate("ms", "Log in"), "Log in");
        assert_eq!(translate("ms", "no such key"), "no such key");
    }
}

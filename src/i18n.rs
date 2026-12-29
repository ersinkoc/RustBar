use std::{collections::BTreeMap, sync::LazyLock};
type Catalog = BTreeMap<String, String>;
static LANGUAGES: LazyLock<[Catalog; 2]> = LazyLock::new(|| {
    [
        include_str!("../locales/en.json"),
        include_str!("../locales/tr.json"),
    ]
    .map(|text| serde_json::from_str(text).expect("Invalid embedded translation"))
});
impl crate::Bar {
    pub fn tr(&self, key: &'static str) -> &'static str {
        LANGUAGES[self.prefs.language]
            .get(key)
            .map(String::as_str)
            .unwrap_or(key)
    }
}
#[test]
fn translations_match() {
    assert!(LANGUAGES[0].keys().eq(LANGUAGES[1].keys()));
    assert!(LANGUAGES.iter().all(|l| l.values().all(|v| !v.is_empty())));
}

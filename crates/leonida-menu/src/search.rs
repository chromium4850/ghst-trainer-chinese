use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use pinyin::ToPinyin;

fn compact(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace() && !matches!(c, '_' | '-' | '\''))
        .flat_map(char::to_lowercase).collect()
}

fn romanize(text: &str) -> (String, String) {
    let mut full = String::new();
    let mut initials = String::new();
    for c in text.chars() {
        if let Some(p) = c.to_pinyin() {
            let syllable = p.plain();
            full.push_str(syllable);
            if let Some(first) = syllable.chars().next() { initials.push(first); }
        } else {
            full.push(c);
            initials.push(c);
        }
    }
    (compact(&full), compact(&initials))
}

pub fn matches(text: &str, query: &str) -> bool {
    let q = compact(query);
    if q.is_empty() || compact(text).contains(&q) { return true; }
    // Keep transliterations across frames instead of rebuilding the catalogue.
    static CACHE: OnceLock<Mutex<HashMap<String, (String, String)>>> = OnceLock::new();
    let mut cache = CACHE.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
    let (full, initials) = cache.entry(text.to_owned()).or_insert_with(|| romanize(text));
    full.contains(&q) || initials.contains(&q)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chinese_full_pinyin_initials_and_latin() {
        for q in ["警车", "jingche", "JING CHE", "jc"] {
            assert!(matches("警车", q), "{q}");
        }
        assert!(matches("突击步枪", "tjbq"));
        assert!(matches("突击步枪", "tuji buqiang"));
        assert!(matches("Police Cruiser", "police"));
        assert!(!matches("警车", "步枪"));
        assert!(!matches("警车", "xyz"));
    }
}

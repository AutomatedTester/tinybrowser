use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use renderer::StorageKey;

const MAX_CACHE_BYTES: usize = 64 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Key {
    origin: StorageKey,
    url: String,
    source_hash: [u8; 32],
}

struct Entry {
    bytecode: Arc<[u8]>,
    last_used: u64,
}

#[derive(Default)]
struct Entries {
    map: HashMap<Key, Entry>,
    bytes: usize,
    clock: u64,
}

// https://html.spec.whatwg.org/multipage/webappapis.html#creating-a-classic-script — the user agent decides how a script is compiled, so compiled code is kept per storage partition and per origin.
#[derive(Default)]
pub(crate) struct CodeCache {
    entries: Mutex<Entries>,
}

impl CodeCache {
    pub(crate) fn get(
        &self,
        origin: StorageKey,
        url: String,
        source_hash: [u8; 32],
    ) -> Option<Arc<[u8]>> {
        let key = Key {
            origin,
            url,
            source_hash,
        };
        let mut entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner);
        entries.clock += 1;
        let clock = entries.clock;
        let entry = entries.map.get_mut(&key)?;
        entry.last_used = clock;
        Some(Arc::clone(&entry.bytecode))
    }

    pub(crate) fn put(
        &self,
        origin: StorageKey,
        url: String,
        source_hash: [u8; 32],
        bytecode: Vec<u8>,
    ) {
        let size = bytecode.len();
        if size == 0 || size > MAX_CACHE_BYTES {
            return;
        }
        let key = Key {
            origin,
            url,
            source_hash,
        };
        let mut entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(old) = entries.map.remove(&key) {
            entries.bytes -= old.bytecode.len();
        }
        while entries.bytes + size > MAX_CACHE_BYTES {
            let Some(oldest) = entries
                .map
                .iter()
                .min_by_key(|(_, entry)| entry.last_used)
                .map(|(key, _)| key.clone())
            else {
                break;
            };
            if let Some(old) = entries.map.remove(&oldest) {
                entries.bytes -= old.bytecode.len();
            }
        }
        entries.clock += 1;
        let last_used = entries.clock;
        entries.bytes += size;
        entries.map.insert(
            key,
            Entry {
                bytecode: bytecode.into(),
                last_used,
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use renderer::StorageKey;

    use super::{CodeCache, MAX_CACHE_BYTES};

    fn origin(text: &str) -> StorageKey {
        StorageKey::from_origin(&url::Url::parse(text).unwrap().origin()).unwrap()
    }

    #[test]
    fn keys_by_origin_url_and_source_hash() {
        let cache = CodeCache::default();
        cache.put(
            origin("https://a.test"),
            "https://c.test/s.js".into(),
            [1; 32],
            vec![7; 4],
        );
        assert_eq!(
            cache
                .get(
                    origin("https://a.test"),
                    "https://c.test/s.js".into(),
                    [1; 32]
                )
                .as_deref(),
            Some(&[7, 7, 7, 7][..])
        );
        assert!(
            cache
                .get(
                    origin("https://b.test"),
                    "https://c.test/s.js".into(),
                    [1; 32]
                )
                .is_none()
        );
        assert!(
            cache
                .get(
                    origin("https://a.test"),
                    "https://c.test/t.js".into(),
                    [1; 32]
                )
                .is_none()
        );
        assert!(
            cache
                .get(
                    origin("https://a.test"),
                    "https://c.test/s.js".into(),
                    [2; 32]
                )
                .is_none()
        );
    }

    #[test]
    fn evicts_the_least_recently_used_entry() {
        let cache = CodeCache::default();
        let half = MAX_CACHE_BYTES / 2;
        cache.put(
            origin("https://a.test"),
            "one".into(),
            [0; 32],
            vec![0; half],
        );
        cache.put(
            origin("https://a.test"),
            "two".into(),
            [0; 32],
            vec![0; half],
        );
        assert!(
            cache
                .get(origin("https://a.test"), "one".into(), [0; 32])
                .is_some()
        );
        cache.put(
            origin("https://a.test"),
            "three".into(),
            [0; 32],
            vec![0; half],
        );
        assert!(
            cache
                .get(origin("https://a.test"), "one".into(), [0; 32])
                .is_some()
        );
        assert!(
            cache
                .get(origin("https://a.test"), "two".into(), [0; 32])
                .is_none()
        );
        assert!(
            cache
                .get(origin("https://a.test"), "three".into(), [0; 32])
                .is_some()
        );
    }
}

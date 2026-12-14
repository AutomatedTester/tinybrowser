use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use rquickjs::{CompiledScript, Ctx, FromJs, context::EvalOptions};

const MIN_SOURCE_BYTES: usize = 8 * 1024;
const MAX_CACHE_BYTES: usize = 64 * 1024 * 1024;

static CACHE: LazyLock<Mutex<Cache>> = LazyLock::new(|| Mutex::new(Cache::default()));

#[derive(Clone, PartialEq, Eq, Hash)]
struct Key {
    partition: String,
    filename: Option<String>,
    strict: bool,
    source_len: usize,
    source_hash: u64,
}

struct Entry {
    source: Arc<str>,
    script: Arc<CompiledScript>,
    last_used: u64,
}

#[derive(Default)]
struct Cache {
    entries: HashMap<Key, Entry>,
    bytes: usize,
    clock: u64,
}

impl Cache {
    fn get(&mut self, key: &Key, source: &str) -> Option<Arc<CompiledScript>> {
        self.clock += 1;
        let clock = self.clock;
        let entry = self.entries.get_mut(key)?;
        if &*entry.source != source {
            return None;
        }
        entry.last_used = clock;
        Some(entry.script.clone())
    }

    fn insert(&mut self, key: Key, source: &str, script: Arc<CompiledScript>) {
        let size = entry_size(source, &script);
        if size > MAX_CACHE_BYTES {
            return;
        }
        if let Some(old) = self.entries.remove(&key) {
            self.bytes -= entry_size(&old.source, &old.script);
        }
        while self.bytes + size > MAX_CACHE_BYTES {
            let Some(oldest) = self
                .entries
                .iter()
                .min_by_key(|(_, entry)| entry.last_used)
                .map(|(key, _)| key.clone())
            else {
                break;
            };
            if let Some(old) = self.entries.remove(&oldest) {
                self.bytes -= entry_size(&old.source, &old.script);
            }
        }
        self.clock += 1;
        self.bytes += size;
        self.entries.insert(
            key,
            Entry {
                source: source.into(),
                script,
                last_used: self.clock,
            },
        );
    }
}

fn entry_size(source: &str, script: &CompiledScript) -> usize {
    source.len() + script.len()
}

fn key(partition: &str, source: &str, options: &EvalOptions) -> Key {
    let mut hasher = DefaultHasher::new();
    source.hash(&mut hasher);
    Key {
        partition: partition.to_owned(),
        filename: options.filename.clone(),
        strict: options.strict,
        source_len: source.len(),
        source_hash: hasher.finish(),
    }
}

// https://html.spec.whatwg.org/multipage/webappapis.html#creating-a-classic-script
// https://github.com/whatwg/html/issues/2614 — cached code is keyed by the origin that ran it, so one origin cannot time another's cache.
pub(crate) fn eval_script<'js, V: FromJs<'js>>(
    ctx: &Ctx<'js>,
    partition: Option<&str>,
    source: &str,
    options: EvalOptions,
) -> rquickjs::Result<V> {
    let Some(partition) = partition.filter(|_| source.len() >= MIN_SOURCE_BYTES) else {
        return ctx.eval_with_options(source, options);
    };
    let key = key(partition, source, &options);
    let cached = CACHE
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(&key, source);
    let script = if let Some(script) = cached {
        script
    } else {
        let script = Arc::new(ctx.compile_script_with_source(source, options)?);
        CACHE
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(key, source, script.clone());
        script
    };
    ctx.eval_compiled(&script)
}

#[cfg(test)]
mod tests {
    use rquickjs::{Context, Runtime, context::EvalOptions};

    use super::{CACHE, MIN_SOURCE_BYTES, eval_script};

    fn script(body: &str) -> String {
        format!("{body}\n/*{}*/", "x".repeat(MIN_SOURCE_BYTES))
    }

    fn options(filename: &str) -> EvalOptions {
        let mut options = EvalOptions::default();
        options.strict = false;
        options.filename = Some(filename.into());
        options
    }

    fn entries(partition: &str) -> usize {
        CACHE
            .lock()
            .unwrap()
            .entries
            .keys()
            .filter(|key| key.partition == partition)
            .count()
    }

    #[test]
    fn reuses_bytecode_and_keeps_function_source() {
        let source =
            script("var cachedTwice = function twice(n) { return n * 2; }; cachedTwice(4)");
        let runtime = Runtime::new().unwrap();
        for _ in 0..2 {
            let context = Context::full(&runtime).unwrap();
            context.with(|ctx| {
                let result: i32 = eval_script(
                    &ctx,
                    Some("https://a.test"),
                    &source,
                    options("https://a.test/s.js"),
                )
                .unwrap();
                assert_eq!(result, 8);
                let text: String = ctx.eval("cachedTwice.toString()").unwrap();
                assert_eq!(text, "function twice(n) { return n * 2; }");
            });
        }
        assert_eq!(entries("https://a.test"), 1);
    }

    #[test]
    fn partitions_by_site_and_follows_source_changes() {
        let runtime = Runtime::new().unwrap();
        let context = Context::full(&runtime).unwrap();
        context.with(|ctx| {
            let first: i32 = eval_script(
                &ctx,
                Some("https://b.test"),
                &script("1"),
                options("https://c.test/s.js"),
            )
            .unwrap();
            let second: i32 = eval_script(
                &ctx,
                Some("https://b.test"),
                &script("2"),
                options("https://c.test/s.js"),
            )
            .unwrap();
            let other: i32 = eval_script(
                &ctx,
                Some("https://d.test"),
                &script("1"),
                options("https://c.test/s.js"),
            )
            .unwrap();
            assert_eq!((first, second, other), (1, 2, 1));
        });
        assert_eq!(entries("https://b.test"), 2);
        assert_eq!(entries("https://d.test"), 1);
    }

    #[test]
    fn reports_syntax_errors_like_an_uncached_eval() {
        let runtime = Runtime::new().unwrap();
        let context = Context::full(&runtime).unwrap();
        context.with(|ctx| {
            let error = eval_script::<()>(
                &ctx,
                Some("https://e.test"),
                &script("let = ;"),
                options("https://e.test/s.js"),
            )
            .unwrap_err();
            assert!(error.is_exception());
            let caught = ctx.catch();
            let name: String = caught
                .as_object()
                .and_then(|object| object.get("name").ok())
                .unwrap_or_default();
            assert_eq!(name, "SyntaxError");
        });
        assert_eq!(entries("https://e.test"), 0);
    }
}

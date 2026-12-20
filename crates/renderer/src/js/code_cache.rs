use std::sync::Arc;

use rquickjs::{CompiledScript, Ctx, FromJs, context::EvalOptions};
use sha2::{Digest, Sha256};

use crate::protocol::{BrowserServices, SerializedOrigin};

const MIN_SOURCE_BYTES: usize = 8 * 1024;

pub(crate) struct CodeCacheScope {
    services: Arc<dyn BrowserServices>,
    origin: SerializedOrigin,
}

impl CodeCacheScope {
    // https://html.spec.whatwg.org/multipage/browsers.html#concept-origin-opaque — an opaque origin has no cache partition, so its scripts are never cached.
    pub(crate) fn new(services: Arc<dyn BrowserServices>, origin: &url::Origin) -> Option<Self> {
        origin.is_tuple().then(|| Self {
            services,
            origin: SerializedOrigin::Tuple(origin.clone()),
        })
    }
}

// https://html.spec.whatwg.org/multipage/webappapis.html#creating-a-classic-script
pub(crate) fn eval_script<'js, V: FromJs<'js>>(
    ctx: &Ctx<'js>,
    scope: Option<&CodeCacheScope>,
    source: &str,
    options: EvalOptions,
) -> rquickjs::Result<V> {
    let (Some(scope), Some(url)) = (
        scope.filter(|_| source.len() >= MIN_SOURCE_BYTES),
        options.filename.clone(),
    ) else {
        return ctx.eval_with_options(source, options);
    };
    let source_hash: [u8; 32] = Sha256::digest(source.as_bytes()).into();
    if let Some(bytecode) = scope
        .services
        .code_cache_get(&scope.origin, &url, source_hash)
    {
        return ctx.eval_compiled(&CompiledScript::from_bytes(bytecode.into()));
    }
    let script = ctx.compile_script_with_source(source, options)?;
    scope
        .services
        .code_cache_put(&scope.origin, &url, source_hash, script.as_bytes().to_vec());
    ctx.eval_compiled(&script)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use rquickjs::{Context, Runtime, context::EvalOptions};
    use sha2::{Digest, Sha256};

    use super::{CodeCacheScope, MIN_SOURCE_BYTES, eval_script};
    use crate::protocol::{BrowserServices, SerializedOrigin, StorageHost};
    use crate::test_services::NullServices;

    fn script(body: &str) -> String {
        format!("{body}\n/*{}*/", "x".repeat(MIN_SOURCE_BYTES))
    }

    fn options(filename: &str) -> EvalOptions {
        let mut options = EvalOptions::default();
        options.strict = false;
        options.filename = Some(filename.into());
        options
    }

    fn origin(text: &str) -> url::Origin {
        url::Url::parse(text).unwrap().origin()
    }

    fn cached(services: &NullServices, at: &str, url: &str, source: &str) -> bool {
        let hash: [u8; 32] = Sha256::digest(source.as_bytes()).into();
        services
            .code_cache_get(&SerializedOrigin::Tuple(origin(at)), url, hash)
            .is_some()
    }

    #[test]
    fn reuses_bytecode_across_runtimes_and_keeps_function_source() {
        let services = Arc::new(NullServices::default());
        let dyn_services: Arc<dyn BrowserServices> = services.clone();
        let scope = CodeCacheScope::new(dyn_services, &origin("https://a.test")).unwrap();
        let source =
            script("var cachedTwice = function twice(n) { return n * 2; }; cachedTwice(4)");
        for _ in 0..2 {
            let runtime = Runtime::new().unwrap();
            let context = Context::full(&runtime).unwrap();
            context.with(|ctx| {
                let result: i32 =
                    eval_script(&ctx, Some(&scope), &source, options("https://a.test/s.js"))
                        .unwrap();
                assert_eq!(result, 8);
                let text: String = ctx.eval("cachedTwice.toString()").unwrap();
                assert_eq!(text, "function twice(n) { return n * 2; }");
            });
        }
        assert!(cached(
            &services,
            "https://a.test",
            "https://a.test/s.js",
            &source
        ));
        assert!(!cached(
            &services,
            "https://b.test",
            "https://a.test/s.js",
            &source
        ));
    }

    #[test]
    fn skips_small_scripts_and_opaque_origins() {
        let services = Arc::new(NullServices::default());
        let dyn_services: Arc<dyn BrowserServices> = services.clone();
        assert!(CodeCacheScope::new(dyn_services.clone(), &url::Origin::new_opaque()).is_none());
        let scope = CodeCacheScope::new(dyn_services, &origin("https://a.test")).unwrap();
        let runtime = Runtime::new().unwrap();
        let context = Context::full(&runtime).unwrap();
        context.with(|ctx| {
            let result: i32 =
                eval_script(&ctx, Some(&scope), "1 + 1", options("https://a.test/s.js")).unwrap();
            assert_eq!(result, 2);
        });
        assert!(!cached(
            &services,
            "https://a.test",
            "https://a.test/s.js",
            "1 + 1"
        ));
    }

    #[test]
    fn reports_syntax_errors_like_an_uncached_eval() {
        let services = Arc::new(NullServices::default());
        let dyn_services: Arc<dyn BrowserServices> = services.clone();
        let scope = CodeCacheScope::new(dyn_services, &origin("https://e.test")).unwrap();
        let source = script("let = ;");
        let runtime = Runtime::new().unwrap();
        let context = Context::full(&runtime).unwrap();
        context.with(|ctx| {
            let error =
                eval_script::<()>(&ctx, Some(&scope), &source, options("https://e.test/s.js"))
                    .unwrap_err();
            assert!(error.is_exception());
            let caught = ctx.catch();
            let name: String = caught
                .as_object()
                .and_then(|object| object.get("name").ok())
                .unwrap_or_default();
            assert_eq!(name, "SyntaxError");
        });
        assert!(!cached(
            &services,
            "https://e.test",
            "https://e.test/s.js",
            &source
        ));
    }
}

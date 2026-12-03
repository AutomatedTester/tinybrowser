use std::sync::OnceLock;

use rquickjs::{CompiledScript, Ctx, Exception, Result, context::EvalOptions};

static BUNDLE: ShimBundle = ShimBundle {
    compressed: include_bytes!(concat!(env!("OUT_DIR"), "/js_blobs/shims.br")),
    decompressed: OnceLock::new(),
};

struct ShimBundle {
    compressed: &'static [u8],
    decompressed: OnceLock<Box<[u8]>>,
}

impl ShimBundle {
    fn bytes(&'static self, ctx: &Ctx<'_>) -> Result<&'static [u8]> {
        if let Some(bytes) = self.decompressed.get() {
            return Ok(bytes);
        }
        let mut bytes = Vec::new();
        brotli_decompressor::BrotliDecompress(&mut &self.compressed[..], &mut bytes)
            .map_err(|err| Exception::throw_internal(ctx, &err.to_string()))?;
        Ok(self.decompressed.get_or_init(|| bytes.into_boxed_slice()))
    }
}

pub(crate) struct ShimBlob {
    offset: usize,
    len: usize,
    compiled: OnceLock<CompiledScript>,
}

impl ShimBlob {
    pub(crate) const fn new(descriptor: &'static [u8]) -> Self {
        let offset =
            u32::from_le_bytes([descriptor[0], descriptor[1], descriptor[2], descriptor[3]])
                as usize;
        let len = u32::from_le_bytes([descriptor[4], descriptor[5], descriptor[6], descriptor[7]])
            as usize;
        Self {
            offset,
            len,
            compiled: OnceLock::new(),
        }
    }

    pub(crate) fn compiled(
        &'static self,
        ctx: &Ctx<'_>,
        wrap: impl FnOnce(&str) -> String,
        filename: &str,
    ) -> Result<&'static CompiledScript> {
        if let Some(cached) = self.compiled.get() {
            return Ok(cached);
        }
        let bytes = BUNDLE.bytes(ctx)?;
        let source = std::str::from_utf8(&bytes[self.offset..self.offset + self.len])
            .map_err(|err| Exception::throw_internal(ctx, &err.to_string()))?;
        let mut options = EvalOptions::default();
        options.filename = Some(filename.to_owned());
        let compiled = ctx.compile_script(wrap(source), options)?;
        Ok(self.compiled.get_or_init(|| compiled))
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    #[test]
    fn blobs_round_trip() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let idl: Vec<_> = fs::read_dir(root.join("../webidl-bindgen/idl"))
            .expect("read IDL corpus")
            .map(|entry| entry.expect("read IDL entry").path())
            .filter(|path| path.extension().is_some_and(|extension| extension == "idl"))
            .map(|path| {
                (
                    path.display().to_string(),
                    fs::read_to_string(path).expect("read IDL extract"),
                )
            })
            .collect();
        let idl: Vec<_> = idl
            .iter()
            .map(|(name, text)| webidl_bindgen::Source { name, text })
            .collect();
        let dir = PathBuf::from(env!("OUT_DIR")).join("js_blobs");
        let manifest = fs::read_to_string(dir.join("manifest.txt")).expect("read blob manifest");
        assert!(!manifest.trim().is_empty(), "blob manifest is empty");
        let compressed = fs::read(dir.join("shims.br")).expect("read packed shims");
        let mut packed = Vec::new();
        brotli_decompressor::BrotliDecompress(&mut &compressed[..], &mut packed)
            .expect("decompress packed shims");
        for line in manifest.lines() {
            let (blob, rest) = line.split_once('\t').expect("manifest blob field");
            let descriptor = fs::read(dir.join(blob)).expect("read blob descriptor");
            let offset = u32::from_le_bytes(
                descriptor[..4]
                    .try_into()
                    .expect("blob descriptor stores a 4-byte offset"),
            ) as usize;
            let len = u32::from_le_bytes(
                descriptor[4..]
                    .try_into()
                    .expect("blob descriptor stores a 4-byte length"),
            ) as usize;
            let out = std::str::from_utf8(&packed[offset..offset + len]).expect("blob is UTF-8");
            let (mode, payload) = rest.split_once('\t').expect("manifest mode field");
            let expected = match mode {
                "single" => fs::read_to_string(root.join(payload)).expect("read shim source"),
                "bundle" => {
                    let (wrap, paths) = payload.split_once('\t').expect("bundle manifest");
                    let (prefix, suffix) = wrap.split_once('|').expect("bundle wrapper");
                    let mut expected = String::from(prefix);
                    for path in paths.split(',') {
                        let source = fs::read_to_string(root.join(path)).expect("read shim source");
                        expected.push_str(&source);
                    }
                    expected.push_str(suffix);
                    expected
                }
                _ => panic!("unknown manifest mode {mode}"),
            };
            let contract_name = blob
                .strip_suffix(".deflate")
                .filter(|_| mode == "bundle")
                .unwrap_or(payload);
            let generated = webidl_bindgen::compile_javascript(
                &idl,
                &webidl_bindgen::Source {
                    name: contract_name,
                    text: &expected,
                },
            )
            .expect("compile JS contracts");
            assert_eq!(
                out, generated.source,
                "{blob} drifted from its ordered sources and IDL contracts"
            );
        }
    }
}

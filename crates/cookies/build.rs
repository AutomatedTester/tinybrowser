use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-env-changed=PROFILE");
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR is set"));
    let source = root.join("src/public_suffix_list.dat");
    println!("cargo:rerun-if-changed={}", source.display());
    let list = fs::read(&source).expect("read the vendored public suffix list");
    let quality = if env::var("PROFILE").as_deref() == Ok("release") {
        11
    } else {
        1
    };
    let params = brotli::enc::BrotliEncoderParams {
        quality,
        lgwin: 22,
        ..brotli::enc::BrotliEncoderParams::default()
    };
    let mut compressed = Vec::new();
    brotli::BrotliCompress(&mut &list[..], &mut compressed, &params)
        .expect("brotli compress the public suffix list");
    let out = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR is set"));
    fs::write(out.join("public_suffix_list.br"), compressed)
        .expect("write the compressed public suffix list");
}

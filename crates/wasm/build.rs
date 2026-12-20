use std::env;
use std::fs;
use std::path::PathBuf;

const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

fn fnv1a_update(mut hash: u64, bytes: &[u8]) -> u64 {
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}

fn main() {
    println!("cargo:rerun-if-changed=wit/browser.wit");
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=TINYBROWSER_SNAPSHOT_BUILD_SEED");

    let mut hash = FNV_OFFSET_BASIS;
    if let Ok(version) = env::var("CARGO_PKG_VERSION") {
        hash = fnv1a_update(hash, version.as_bytes());
    }
    for path in ["wit/browser.wit", "Cargo.toml", "build.rs"] {
        if let Ok(bytes) = fs::read(path) {
            hash = fnv1a_update(hash, &bytes);
        }
    }
    if let Ok(seed) = env::var("TINYBROWSER_SNAPSHOT_BUILD_SEED") {
        hash = fnv1a_update(hash, seed.as_bytes());
    }
    if hash == 0 {
        hash = 1;
    }

    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is set by Cargo"));
    let generated = format!(
        "pub(crate) const BUILD_FINGERPRINT: u64 = 0x{:04x}_{:04x}_{:04x}_{:04x}_u64;\n",
        (hash >> 48) & 0xffff,
        (hash >> 32) & 0xffff,
        (hash >> 16) & 0xffff,
        hash & 0xffff,
    );
    fs::write(out_dir.join("snapshot_build.rs"), generated).expect("write snapshot_build.rs");
}

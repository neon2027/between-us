use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};

fn main() {
    println!("cargo::rerun-if-changed=database/migrations");
    println!("cargo::rerun-if-changed=database/schema");
    println!("cargo::rerun-if-changed=public/between-us-assets");
    println!("cargo::rustc-env=ASSETS_VERSION={}", assets_version());
}

// Production serves assets with a year-long cache, so their URLs change whenever their contents do...
fn assets_version() -> String {
    let mut paths: Vec<_> = fs::read_dir("public/between-us-assets")
        .expect("public/between-us-assets exists")
        .map(|entry| entry.expect("readable asset").path())
        .collect();
    paths.sort();

    let mut hasher = DefaultHasher::new();
    for path in paths {
        path.file_name().hash(&mut hasher);
        fs::read(&path).expect("readable asset").hash(&mut hasher);
    }

    format!("{:x}", hasher.finish())
}

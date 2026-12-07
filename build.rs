use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-env-changed=COLOURING_DEFAULTS");
    println!("cargo:rerun-if-changed=defaults.json");
    let source = std::env::var_os("COLOURING_DEFAULTS").map(PathBuf::from).unwrap_or_else(|| "defaults.json".into());
    let text = std::fs::read_to_string(&source).unwrap_or_else(|_| "{}".into());
    serde_json::from_str::<serde_json::Value>(&text).expect("defaults file is not valid JSON");
    let out = PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("defaults.json");
    std::fs::write(out, text).unwrap();
}

// Embebe el icono (assets/app.ico) en el .exe de Windows usando windres.
// En otros sistemas o si windres no está disponible, no hace nada.
fn main() {
    println!("cargo:rerun-if-changed=assets/app.ico");
    println!("cargo:rerun-if-changed=assets/app.rc");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let out_dir = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap_or_default());
    let obj = out_dir.join("app_icon.o");
    let status = std::process::Command::new("windres")
        .args(["-i", "assets/app.rc", "-o"])
        .arg(&obj)
        .arg("--target=pe-x86-64")
        .status();
    match status {
        Ok(s) if s.success() => {
            println!("cargo:rustc-link-arg={}", obj.display());
        }
        _ => {
            println!("cargo:warning=windres no disponible: el .exe no lleva icono embebido");
        }
    }
}

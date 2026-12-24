use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=LCD-395.manifest");
    println!("cargo:rerun-if-changed=assets/corelcd.rc");
    println!("cargo:rerun-if-changed=assets/corelcd.ico");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let object = out_dir.join("corelcd_res.o");
    let windres = PathBuf::from(r"C:\msys64\mingw64\bin\windres.exe");
    let compiler = if windres.exists() {
        windres
    } else {
        PathBuf::from("windres")
    };
    // Run windres inside assets/ so relative paths "corelcd.ico"
    // and "../LCD-395.manifest" in corelcd.rc always resolve properly.
    let status = Command::new(&compiler)
        .current_dir("assets")
        .args(["corelcd.rc", "-O", "coff", "-o"])
        .arg(&object)
        .status()
        .expect("Failed to run windres to embed CoreLCD icon and manifest");
    if !status.success() {
        panic!("windres failed to compile assets/corelcd.rc");
    }
    println!("cargo:rustc-link-arg={}", object.display());
}

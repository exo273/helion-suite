use std::{env, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rustc-check-cfg=cfg(gl_materials)");
    println!("cargo:rerun-if-changed=src/material_gl.c");
    println!("cargo:rerun-if-env-changed=CC");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("material_gl.o");
    if Command::new(env::var_os("CC").unwrap_or_else(|| "cc".into()))
        .args(["-O2", "-fPIC", "-std=c11", "-c", "src/material_gl.c", "-o"])
        .arg(&out)
        .status()
        .is_ok_and(|s| s.success())
    {
        println!("cargo:rustc-cfg=gl_materials");
        println!("cargo:rustc-link-arg={}", out.display());
        println!("cargo:rustc-link-arg=-lEGL");
        println!("cargo:rustc-link-arg=-lGLESv2");
    } else {
        println!("cargo:warning=EGL/GLES3 unavailable, using Cairo materials")
    }
}

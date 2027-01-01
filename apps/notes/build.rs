use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=icons/spaces");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut icons = fs::read_dir("icons/spaces")
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|s| s.ends_with(".svg"))
        .collect::<Vec<_>>();
    icons.sort();
    let mut xml = String::from(r#"<gresources><gresource prefix="/helion/spaces">"#);
    for file in icons {
        let name = file.strip_suffix(".svg").unwrap();
        assert!(name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-'));
        xml.push_str(&format!(
            r#"<file alias="helion-{name}-symbolic.svg">{file}</file>"#
        ));
    }
    xml.push_str("</gresource></gresources>");
    let manifest = out.join("spaces.xml");
    fs::write(&manifest, xml).unwrap();
    let status = Command::new("glib-compile-resources")
        .arg("--sourcedir=icons/spaces")
        .arg("--target")
        .arg(out.join("spaces.gresource"))
        .arg(manifest)
        .status()
        .expect("Install glib-compile-resources to build Helion");
    assert!(status.success());
}

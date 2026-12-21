use std::env;

/// DLLs that are only looked for when they are needed. Windows would otherwise load them
/// before `main` can say where from, and most are only for the editor.
const LATE: [&str; 10] = [
    "d3d11.dll",
    "dcomp.dll",
    "dwmapi.dll",
    "dwrite.dll",
    "dxgi.dll",
    "icuuc.dll",
    "msimg32.dll",
    "uiautomationcore.dll",
    "userenv.dll",
    "winmm.dll",
];

fn main() {
    let version = env::var("CARGO_PKG_VERSION").unwrap();
    let numbers = version.split('-').next().unwrap().replace('.', ",");
    let macros = [
        format!("VERSION_TEXT=\"{version}\""),
        format!("VERSION_NUMBERS={numbers},0"),
    ];
    println!("cargo:rerun-if-changed=assets/rustaim.ico");
    embed_resource::compile("assets/rustaim.rc", macros)
        .manifest_required()
        .unwrap();

    // The exe often stays in Downloads, where a website can put a file with the name of a
    // system DLL. These make Windows look in its own folder only; `main` covers the rest.
    println!("cargo:rustc-link-arg-bins=/DEPENDENTLOADFLAG:0x800");
    println!("cargo:rustc-link-arg-bins=delayimp.lib");
    for dll in LATE {
        println!("cargo:rustc-link-arg-bins=/DELAYLOAD:{dll}");
    }
}

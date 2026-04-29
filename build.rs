fn main() {
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();

    if target_os == "windows" {
        println!("cargo:rerun-if-changed=minigoat-manifest.rc");
        println!("cargo:rerun-if-changed=minigoat.exe.manifest");
        println!("cargo:rerun-if-changed=icon.ico");
        embed_resource::compile("minigoat-manifest.rc", embed_resource::NONE)
            .manifest_required()
            .unwrap();
    }
}

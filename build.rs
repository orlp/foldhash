fn main() {
    println!("cargo:rustc-check-cfg=cfg(nightly)");

    if is_nightly() {
        println!("cargo:rustc-cfg=nightly");
    }
}

fn is_nightly() -> bool {
    std::env::var_os("RUSTC_BOOTSTRAP").is_some()
        || matches!(
            rustc_version::version_meta().unwrap().channel,
            rustc_version::Channel::Dev | rustc_version::Channel::Nightly
        )
}

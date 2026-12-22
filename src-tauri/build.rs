fn main() {
    let windows_gnu = std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu");

    if windows_gnu {
        println!("cargo:rustc-link-arg-cdylib=--exclude-all-symbols");
    }

    tauri_build::build();
}

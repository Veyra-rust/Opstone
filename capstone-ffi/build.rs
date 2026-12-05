fn main() {
    match std::env::var("CARGO_CFG_TARGET_OS").as_deref() {
        Ok("macos") => {
            println!("cargo:rustc-cdylib-link-arg=-Wl,-install_name,@rpath/libcapstone.5.dylib");
            println!("cargo:rustc-cdylib-link-arg=-Wl,-compatibility_version,5.0.0,-current_version,5.0.9");
        }
        Ok("linux") | Ok("freebsd") => {
            println!("cargo:rustc-cdylib-link-arg=-Wl,-soname,libcapstone.so.5");
        }
        _ => {}
    }
}

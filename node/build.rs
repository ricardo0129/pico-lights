use std::env;
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;

fn main() {
    // Custom build args
    let wifi_network = env::var("WIFI_NETWORK").unwrap();
    let wifi_password = env::var("WIFI_PASSWORD").unwrap();
    let server_address = env::var("SERVER_ADDRESS").unwrap();
    println!("cargo:rustc-env=WIFI_NETWORK={}", wifi_network.trim());
    println!("cargo:rustc-env=WIFI_PASSWORD={}", wifi_password.trim());
    println!("cargo:rustc-env=SERVER_ADDRESS={}", server_address.trim());

    // Embedded boiler plate
    let out = &PathBuf::from(env::var_os("OUT_DIR").unwrap());
    File::create(out.join("memory.x"))
        .unwrap()
        .write_all(include_bytes!("memory.x"))
        .unwrap();
    println!("cargo:rustc-link-search={}", out.display());
    println!("cargo:rerun-if-changed=memory.x");
    println!("cargo:rustc-link-arg-bins=--nmagic");
    println!("cargo:rustc-link-arg-bins=-Tlink.x");
    println!("cargo:rustc-link-arg-bins=-Tdefmt.x");
}

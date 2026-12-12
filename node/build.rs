use std::env;
use std::fs;
use std::path::PathBuf;

enum Chip {
    RP2040,
    RP235x,
}

fn main() {
    // Custom build args
    let wifi_network = env::var("WIFI_NETWORK").unwrap();
    let wifi_password = env::var("WIFI_PASSWORD").unwrap();
    let server_address = env::var("SERVER_ADDRESS").unwrap();
    println!("cargo:rustc-env=WIFI_NETWORK={}", wifi_network.trim());
    println!("cargo:rustc-env=WIFI_PASSWORD={}", wifi_password.trim());
    println!("cargo:rustc-env=SERVER_ADDRESS={}", server_address.trim());

    let chip: Chip = if env::var_os("CARGO_FEATURE_RP2040").is_some() {
        Chip::RP2040
    } else {
        Chip::RP235x
    };

    let memory_file = match chip {
        Chip::RP2040 => "memory_rp2040.x",
        Chip::RP235x => "memory_rp2350.x",
    };

    // Embedded boiler plate
    let out = &PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::copy(memory_file, out.join("memory.x")).unwrap();
    println!("cargo:rustc-link-search={}", out.display());

    // By default, Cargo will re-run a build script whenever
    // any file in the project changes. By specifying `memory.x`
    // here, we ensure the build script is only re-run when
    // `memory.x` is changed.
    println!("cargo:rerun-if-changed=memory.x");

    println!("cargo:rustc-link-arg-bins=--nmagic");
    println!("cargo:rustc-link-arg-bins=-Tlink.x");
    println!("cargo:rustc-link-arg-bins=-Tdefmt.x");
    if let Chip::RP2040 = chip {
        println!("cargo:rustc-link-arg-bins=-Tlink-rp.x");
    }
}

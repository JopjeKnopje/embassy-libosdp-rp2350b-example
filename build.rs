//! This build script copies the `memory.x` file from the crate root into
//! a directory where the linker can always find it at build time.
//! For many projects this is optional, as the linker always searches the
//! project root directory -- wherever `Cargo.toml` is. However, if you
//! are using a workspace or have a more complicated build setup, this
//! build script becomes required. Additionally, by requesting that
//! Cargo re-run the build script whenever `memory.x` is changed,
//! updating `memory.x` ensures a rebuild of the application with the
//! new memory settings.

use std::env;
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    // Put `memory.x` in our output directory and ensure it's
    // on the linker search path.
    let out = &PathBuf::from(env::var_os("OUT_DIR").unwrap());
    File::create(out.join("memory.x"))
        .unwrap()
        .write_all(include_bytes!("memory.x"))
        .unwrap();

    // By default, Cargo will re-run a build script whenever
    // any file in the project changes. By specifying `memory.x`
    // here, we ensure the build script is only re-run when
    // `memory.x` is changed.
    println!("cargo:rerun-if-changed=memory.x");

    println!("cargo:rustc-link-arg-bins=--nmagic");
    println!("cargo:rustc-link-arg-bins=-Tlink.x");
    println!("cargo:rustc-link-arg-bins=-Tdefmt.x");

    // LibOSDP formats its log messages and default PD names with snprintf()
    // and vsnprintf(); take them from newlib-nano in the Arm GNU toolchain,
    // using the multilib that matches thumbv7em-none-eabihf.
    let libc = Command::new("arm-none-eabi-gcc")
        .args([
            "-mthumb",
            "-mcpu=cortex-m0plus",
            "-mfloat-abi=soft",
            // TODO: Figure out correct version?
            "-mfpu=fpv4-sp-d16",
            "-print-file-name=libc_nano.a",
        ])
        .output()
        .expect("arm-none-eabi-gcc is needed to locate newlib");
    let libc = PathBuf::from(String::from_utf8(libc.stdout).unwrap().trim());
    println!(
        "cargo:rustc-link-search={}",
        libc.parent().unwrap().display()
    );
    println!("cargo:rustc-link-lib=static=c_nano");
}

//! `limberdev-native.exe` says which of Microsoft's Direct3D 12 runtimes it wants, as every program that brings one: by two names it exports.
#[path = "../../../build_support/identity.rs"]
mod identity;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../../build_support/identity.rs");
    identity::identity("rustc-link-arg-bins", "limberdev-native.exe", "LimberDev: starts the native engine");
    identity::identity("rustc-link-arg-cdylib", "limberdev_native.dll", "LimberDev: the native engine");
    println!("cargo:rustc-link-arg-bins=/EXPORT:D3D12SDKVersion,DATA");
    println!("cargo:rustc-link-arg-bins=/EXPORT:D3D12SDKPath,DATA");
}

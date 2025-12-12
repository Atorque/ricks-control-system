// Build script for Ricks Control System
// Add build-time configuration here

fn main() {
    // Detect target platform
    let target = std::env::var("TARGET").unwrap();
    
    println!("cargo:rerun-if-changed=build.rs");
    
    // Raspberry Pi specific build configuration
    if target.contains("aarch64") || target.contains("armv7") {
        println!("cargo:rustc-cfg=raspberry_pi");
        println!("Building for Raspberry Pi target: {}", target);
    }
}

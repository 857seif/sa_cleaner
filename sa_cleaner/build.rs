use std::env;

fn main() {
    let target = env::var("TARGET").expect("Cargo did not provide TARGET");
    if !target.contains("windows") {
        panic!("SA Cleaner is a Windows-only application (target: {target})");
    }

    let mut build = cc::Build::new();
    build.cpp(true).file("src/cpp/engine.cpp").include("src/cpp");

    if target.contains("windows-gnu") {
        build.flag_if_supported("-static-libgcc");
        build.flag_if_supported("-static-libstdc++");
        build.cpp_link_stdlib_static(true);
    }
    build.compile("sacleaner_cpp");

    for lib in ["advapi32", "kernel32", "gdi32", "user32", "shell32", "psapi"] {
        println!("cargo:rustc-link-lib={lib}");
    }

    if target.contains("windows-gnu") {
        println!("cargo:rustc-link-arg=-static-libgcc");
        println!("cargo:rustc-link-arg=-static-libstdc++");
    }

    println!("cargo:rerun-if-changed=src/cpp/engine.cpp");
    println!("cargo:rerun-if-changed=src/cpp/engine.h");
}

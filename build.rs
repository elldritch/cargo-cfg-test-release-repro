fn main() {
    if cfg!(debug_assertions) {
        println!("cargo::rustc-env=RELEASE_MODE=debug");
    } else {
        println!("cargo::rustc-env=RELEASE_MODE=production");
    }

    if cfg!(test) {
        println!("cargo::rustc-env=TEST_MODE=yes");
    } else {
        println!("cargo::rustc-env=TEST_MODE=no");
    }
}

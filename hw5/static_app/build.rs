use std::env;
use std::path::PathBuf;

fn main() {
    // OUT_DIR = target/<profile>/build/static_app-xxx/out, поднимаемся до target/<profile>
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let profile_dir = out_dir.ancestors().nth(3).unwrap();

    // через -lsmart_socket линкер выберет .dylib (он лежит рядом),
    // поэтому отдаём ему сам файл .a
    let lib = profile_dir.join("libsmart_socket.a");
    println!("cargo:rustc-link-arg={}", lib.display());
}

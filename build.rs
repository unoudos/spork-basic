// En WebAssembly la pila del intérprete se fija al enlazar (16 MB); en el resto de destinos no hace nada.
// En Windows se incrusta el icono del rayo (icons/spk.ico) en spk.exe y spkw.exe.
fn main() {
    if std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("wasm32") {
        println!("cargo:rustc-link-arg=-zstack-size=16777216");
    }
    println!("cargo:rerun-if-changed=icons/spk.ico");
    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winres::WindowsResource::new();
        res.set_icon("icons/spk.ico");
        if let Err(e) = res.compile() {
            println!("cargo:warning=no se pudo incrustar el icono: {e}");
        }
    }
}

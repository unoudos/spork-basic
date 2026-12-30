mod ast;
mod checker;
mod sugar;
mod vector;
mod gui;
mod interp;
mod lexer;
mod media;
mod capture;
mod hof;
mod generics;
mod modules;
mod native;
mod rs;
mod json;
mod ext;
mod extra;
mod storage;
mod sql;
mod web_opts;
mod emit_kt;
mod emit_rs;
mod emit_ts;
mod ring;
#[cfg(not(target_arch = "wasm32"))]
mod wasm;
#[cfg(not(target_arch = "wasm32"))]
mod wsk;
#[cfg(target_arch = "wasm32")]
mod wsk {
    // sin paquetes .wsk en WebAssembly
    use std::path::{Path, PathBuf};
    pub fn spk_page(_: &str, _: &str) -> String { String::new() }
    pub fn extract(_: &[u8], _: Option<&Path>) -> Result<PathBuf, String> { Err("no disponible en wasm".into()) }
    pub fn entry(_: &Path) -> Option<PathBuf> { None }
}
mod io;
mod audio;
mod mix;
#[cfg(feature = "hw")]
mod ws;
mod xml;
mod parser;
mod forms;
#[cfg(feature = "jit")]
mod jit;

use std::process::exit;
use std::sync::mpsc;
use std::time::Duration;

fn compile(path: &str) -> ast::Program {
    let code = std::fs::read_to_string(path).unwrap_or_else(|e| {
        eprintln!("No puedo leer {}: {}", path, e);
        exit(1)
    });

    if code.trim_start().starts_with("#@spk3d") { modules::SPK3D_SCRIPT.with(|c| c.set(true)); }
    emit_ts::INT53.store(emit_ts::has_int53(&code), std::sync::atomic::Ordering::Relaxed);
    let toks = lexer::lex(&code).unwrap_or_else(|e| {
        eprintln!("Error léxico: {}", e);
        exit(1)
    });

    let mut prog = parser::Parser::new(toks).program().unwrap_or_else(|e| {
        eprintln!("Error de sintaxis: {}", e);
        exit(1)
    });
    // modo formulario (VB6/Delphi): `form ...` en el código, o `assets/<programa>.ui.json` si no hay `main`
    if prog.form.is_none() && !prog.funcs.iter().any(|f| f.name == "main") {
        if let Some(side) = forms::sidecar(path) {
            let form = std::fs::read_to_string(&side).map_err(|e| e.to_string()).and_then(|t| forms::from_json(&t)).unwrap_or_else(|e| {
                eprintln!("{}: {}", side.display(), e);
                exit(1)
            });
            prog.form = Some(form);
        }
    }
    if let Some(form) = prog.form.take() {
        forms::expand(&mut prog, &form).unwrap_or_else(|e| {
            eprintln!("Error de sintaxis: {}", e);
            exit(1)
        });
    }
    capture::lift(&mut prog);

    let dir = std::path::Path::new(path).parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let prog = modules::link(prog, &dir).unwrap_or_else(|e| {
        if e.starts_with("Error") { eprintln!("{}", e); } else { eprintln!("Error de módulos: {}", e); }
        exit(1)
    });

    let mut prog = prog;
    let errs = checker::check(&mut prog);
    if !errs.is_empty() {
        for e in &errs {
            eprintln!("Error de tipos: {}", e);
        }
        eprintln!("{} error(es). No se ejecuta.", errs.len());
        exit(1);
    }

    hof::prune(&mut prog);
    prog
}

fn execute(cmd: &str, file: &str) {
    interp::set_asset_base(file);
    interp::reset_ui();
    native::reset();
    // `#@wasm`: solo se compilan los bloques rs{} a WebAssembly (ver wasm.rs); no hace falta compilar el .sb
    #[cfg(not(target_arch = "wasm32"))]
    if cmd == "run" && std::fs::read_to_string(file).ok().and_then(|c| c.lines().next().and_then(|l| l.trim().strip_prefix("#@").and_then(|d| d.split_whitespace().next().map(|w| w == "wasm")))) == Some(true) {
        wasm::run_target(file);
        return;
    }
    if matches!(cmd, "run" | "interp") { rs::set_main(std::path::Path::new(file)); }
    let directo = cmd == "rs" || (matches!(cmd, "run" | "check")
        && std::fs::read_to_string(file).is_ok_and(|c| c.lines().next().and_then(|l| l.split_whitespace().next()) == Some("#@rs")));
    if directo { rs::set_direct(); }
    let prog = compile(file);

    // `#@kt` en la primera línea: el programa se genera como Kotlin y (si hay kotlinc) se compila y ejecuta
    let first = std::fs::read_to_string(file).ok().and_then(|c| c.lines().next().map(|l| l.trim().to_string())).unwrap_or_default();
    // `#@and` es lo mismo que `#@kt-and`, con las mismas opciones (`compose`, `norun`)
    let first = match first.strip_prefix("#@and") { Some(r) if r.is_empty() || r.starts_with(char::is_whitespace) => format!("#@kt-and{}", r), _ => first };
    // `#@kt-native` (o `#@kt-nativo`): Kotlin/Native sin JVM; hace lo mismo que `spk ktn` y además compila con Gradle y ejecuta
    let hdr_native = cmd == "run" && ["#@kt-native", "#@kt-nativo"].iter().any(|h| first == *h || first.starts_with(&format!("{} ", h)));
    let cmd = if hdr_native { "ktn" } else { cmd };
    // `#@kt-and`: Kotlin para Android (sin main de JVM; entrada `sbMain`). Solo genera el .kt, no compila ni ejecuta
    if cmd == "run" && (first == "#@kt-and" || first.starts_with("#@kt-and ")) {
        // `#@kt-and compose`: la ventana se pinta con Jetpack Compose en vez de WebView
        let compose = first.split_whitespace().any(|w| w == "compose");
        let (runtime, code) = if compose { emit_kt::emit_split_compose(&prog) } else { emit_kt::emit_split(&prog, true) }
            .unwrap_or_else(|e| { eprintln!("Error al generar Kotlin:\n{}", e); exit(1) });
        let code_has_ui = if compose { code.contains("sbui_") } else { runtime.contains("object SbUi") };
        let kt = target_file(file, "kt", "kt");
        std::fs::write(&kt, &code).unwrap_or_else(|e| { eprintln!("No puedo escribir {}: {}", kt.display(), e); exit(1) });
        write_runtime(&kt, "SbRuntime.kt", &runtime);
        println!("Kotlin para Android generado en {} (llama a sbMain() desde tu Activity o servicio)", kt.display());
        let ui_kt = kt.with_file_name("SbUi.kt");
        if code_has_ui && compose { write_runtime(&kt, "SbUi.kt", UI_COMPOSE); } else if is_generated_kt(&ui_kt) { let _ = std::fs::remove_file(&ui_kt); }
        write_runtime(&kt, "SbDevice.kt", SB_DEVICE);
        if code_has_ui {
            let act = kt.with_file_name("MainActivity.kt");
            let (mine, other) = if compose { (ACTIVITY_COMPOSE, ACTIVITY_WEB) } else { (ACTIVITY_WEB, ACTIVITY_COMPOSE) };
            // una MainActivity.kt tocada a mano se respeta; la plantilla del otro modo se cambia por la de este
            let old = std::fs::read_to_string(&act).ok();
            if old.as_deref().map_or(true, |t| t.replace('\r', "") == other.replace('\r', "")) {
                let _ = std::fs::write(&act, mine);
                println!("Con ventana: MainActivity.kt escrito junto al .kt; necesita {} en gradle", if compose { "Jetpack Compose (material3 y activity-compose)" } else { "lo mismo que el proyecto _android: libspkui.so y el Kotlin de wry" });
            }
        }
        // `#@kt-and` / `#@kt-and run`: además crea el proyecto Gradle, arranca el emulador, instala y lanza la app
        if first.split_whitespace().any(|w| w == "norun") { return; }
        let source = std::fs::read_to_string(file).unwrap_or_default();
        android_run(file, &source, &code, &runtime, code_has_ui, compose);
        return;
    }
    if cmd == "cs" || (cmd == "run" && (first == "#@cs" || first.starts_with("#@cs "))) {
        eprintln!("C# se ha quitado de spk: ya no existen `spk cs` ni `#@cs`. Para .NET no hay destino; usa `#@kt`, `#@html` o ejecútalo con spk.");
        exit(1);
    }
    let kt_directive = cmd == "run" && (first == "#@kt" || first.starts_with("#@kt "));
    // `#@kt compose` (y `norun`): proyecto Gradle con la ventana en Compose para escritorio, sin emulador
    if kt_directive && first.split_whitespace().any(|w| w == "compose") {
        desktop_compose(file, &prog, !first.split_whitespace().any(|w| w == "norun"));
        return;
    }
    if kt_directive {
        let libs = KtLibs::read(file);
        // con `#@maven` las librerías (y las suyas) las descarga Gradle
        if !libs.maven.is_empty() {
            gradle_jvm(file, &prog, &libs, !first.split_whitespace().any(|w| w == "norun"));
            return;
        }
        let (runtime, mut code) = emit_kt::emit_split(&prog, false).unwrap_or_else(|e| { eprintln!("Error al generar Kotlin:\n{}", e); exit(1) });
        // con `#@jar` la clase de entrada se llama por su nombre (`java -jar` no admite más classpath)
        if !libs.jars.is_empty() { code.insert_str(0, "@file:JvmName(\"SbMain\")\n"); }
        let cp = std::env::join_paths(&libs.jars).unwrap_or_default();
        let kt = target_file(file, "kt", "kt");
        let jar = kt.with_extension("jar");
        std::fs::write(&kt, code).unwrap_or_else(|e| { eprintln!("No puedo escribir {}: {}", kt.display(), e); exit(1) });
        let rt = write_runtime(&kt, "SbRuntime.kt", &runtime);
        let kc = find_kotlinc();
        let mut kcmd = std::process::Command::new(&kc);
        kcmd.arg(&kt).arg(&rt).args(["-nowarn", "-include-runtime", "-d"]).arg(&jar);
        if !libs.jars.is_empty() { kcmd.arg("-cp").arg(&cp); }
        let built = kcmd.status();
        match built {
            Ok(st) if st.success() => {
                let dir = std::path::Path::new(file).parent().map(|d| if d.as_os_str().is_empty() { std::path::PathBuf::from(".") } else { d.to_path_buf() }).unwrap_or_else(|| ".".into());
                let dir = std::fs::canonicalize(&dir).map(|c| c.to_string_lossy().trim_start_matches(r"\\?\").to_string()).unwrap_or_else(|_| dir.to_string_lossy().to_string());
                let mut jc = std::process::Command::new("java");
                // el GC en serie va el doble de rápido que G1 en programas que crean muchos structs (sin coste en los demás)
                jc.arg("-XX:+UseSerialGC");
                if libs.jars.is_empty() { jc.arg("-jar").arg(&jar); }
                else {
                    let mut all = vec![std::path::absolute(&jar).unwrap_or_else(|_| jar.clone())];
                    all.extend(libs.jars.iter().cloned());
                    jc.arg("-cp").arg(std::env::join_paths(all).unwrap_or_default()).arg("SbMain");
                }
                jc.args(std::env::args().skip(3)).env("SPK_ASSET_DIR", dir);
                if let Ok(me) = std::env::current_exe() { jc.env("SPK_EXE", me); }
                let st = jc.status();
                exit(st.ok().and_then(|s| s.code()).unwrap_or(1));
            }
            Ok(_) => { eprintln!("kotlinc ha fallado con {}", kt.display()); exit(1) }
            Err(_) => { eprintln!("Kotlin generado en {} (no encuentro kotlinc en el PATH para compilarlo)", kt.display()); return; }
        }
    }
    // `#@ts`, `#@js`, `#@html`: genera el archivo junto al .sb; ts/js se ejecutan con bun (o node si no hay bun)
    if cmd == "run" {
        let k = first.strip_prefix("#@").and_then(|d| d.split_whitespace().next()).unwrap_or("");
        if k == "spk3d" {
            let code = emit_ts::emit_opts(&prog, emit_ts::Out::Spk3d, "", true).unwrap_or_else(|e| { eprintln!("Error al generar spk3d:\n{}", e); exit(1) });
            let out = std::path::Path::new(file).with_extension("js");
            std::fs::write(&out, code).unwrap_or_else(|e| { eprintln!("No puedo escribir {}: {}", out.display(), e); exit(1) });
            println!("Script de Spk3d generado en {}", out.display());
            return;
        }
        // `#@htv` / `#@htx`: la misma página que `#@html` pero con extensión .htv (ventana de spkui) o .htx (consola web)
        if matches!(k, "ts" | "js" | "html" | "htv" | "htx") {
            // opciones de publicación (todas opcionales): single, pwa, serve, theme=…, port=…, host=…, open
            let wo = web_opts::Opts::parse(&first.split_whitespace().skip(1).map(String::from).collect::<Vec<_>>());
            let wo = if matches!(k, "html" | "htv" | "htx") { wo } else { web_opts::Opts::default() };
            let inline = first.split_whitespace().any(|w| w == "inline") || wo.single;
            let kind = match k { "ts" => emit_ts::Out::Ts, "js" => emit_ts::Out::Js, _ if inline => emit_ts::Out::Html, _ => emit_ts::Out::HtmlAssets };
            let title = std::path::Path::new(file).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            let min = first.split_whitespace().any(|w| w == "min");
            let mut code = emit_ts::emit_opts(&prog, kind, &title, min).unwrap_or_else(|e| { eprintln!("Error al generar {}:\n{}", k, e); exit(1) });
            let src_dir = prog_dir(file);
            if wo.single { code = web_opts::embed_assets(code, &src_dir); }
            if wo.pwa { code = web_opts::pwa_patch(code, &wo, web_opts::has_icon_png(&src_dir)); }
            // las páginas van a su carpeta (<nombre>_html/…); ts y js son un solo archivo junto al .sb
            let web = matches!(k, "html" | "htv" | "htx");
            let out = if web { target_file(file, k, k) } else { std::path::Path::new(file).with_extension(k) };
            if web && !wo.single { copy_program_assets(file, &out, &code); }
            std::fs::write(&out, code).unwrap_or_else(|e| { eprintln!("No puedo escribir {}: {}", out.display(), e); exit(1) });
            if matches!(k, "html" | "htv" | "htx") {
                if !inline { write_web_assets(&out, &std::fs::read_to_string(&out).unwrap_or_default()); }
                println!("{} generado en {}", if k == "html" { "HTML".to_string() } else { k.to_uppercase() }, out.display());
                web_finish(&out, &title, &wo, &src_dir);
                // `#@htv` / `#@htx`: además se abre en una ventana (como siempre hicieron los .htv/.htx); `noopen` en la directiva lo evita
                if k != "html" && !first.split_whitespace().any(|w| w == "noopen") {
                    if let Ok(me) = std::env::current_exe() {
                        let st = std::process::Command::new(me).arg(&out).status();
                        exit(st.ok().and_then(|s| s.code()).unwrap_or(1));
                    }
                }
                return;
            }
            let rt = if cfg!(windows) { ["bun.exe", "bun", "node"] } else { ["bun", "bun", "node"] };
            for r in rt {
                if let Ok(st) = std::process::Command::new(r).arg(&out).args(std::env::args().skip(3)).status() { exit(st.code().unwrap_or(1)); }
            }
            println!("{} generado en {} (no encuentro bun ni node para ejecutarlo)", k.to_uppercase(), out.display());
            return;
        }
    }
    if matches!(cmd, "ts" | "js" | "html") {
        // `spk html programa.sb` escribe la carpeta <nombre>_html/; `--stdout` saca la página (un solo archivo) por la salida estándar
        let to_file = std::env::args().any(|x| x == "-o");
        let stdout = !to_file && (cmd != "html" || std::env::args().any(|x| x == "--stdout"));
        let wo = web_opts::Opts::parse(&std::env::args().skip(3).collect::<Vec<_>>());
        let wo = if cmd == "html" { wo } else { web_opts::Opts::default() };
        let inline = std::env::args().any(|x| x == "--inline") || stdout || wo.single;
        let kind = match cmd { "ts" => emit_ts::Out::Ts, "js" => emit_ts::Out::Js, _ if inline => emit_ts::Out::Html, _ => emit_ts::Out::HtmlAssets };
        let title = std::path::Path::new(file).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        let min = std::env::args().any(|x| x == "--min");
        match emit_ts::emit_opts(&prog, kind, &title, min) {
            Ok(mut code) => {
                let src_dir = prog_dir(file);
                if wo.single { code = web_opts::embed_assets(code, &src_dir); }
                if wo.pwa { code = web_opts::pwa_patch(code, &wo, web_opts::has_icon_png(&src_dir)); }
                let a: Vec<String> = std::env::args().collect();
                match a.iter().position(|x| x == "-o").and_then(|i| a.get(i + 1)) {
                    Some(o) => {
                        std::fs::write(o, &code).unwrap_or_else(|e| { eprintln!("No puedo escribir {}: {}", o, e); exit(1) });
                        if matches!(kind, emit_ts::Out::HtmlAssets) { write_web_assets(std::path::Path::new(o), &code); }
                        web_finish(std::path::Path::new(o), &title, &wo, &src_dir);
                    }
                    None if stdout => print!("{}", code),
                    None => {
                        let out = target_file(file, "html", "html");
                        if !wo.single { copy_program_assets(file, &out, &code); }
                        std::fs::write(&out, &code).unwrap_or_else(|e| { eprintln!("No puedo escribir {}: {}", out.display(), e); exit(1) });
                        if matches!(kind, emit_ts::Out::HtmlAssets) { write_web_assets(&out, &code); }
                        println!("HTML generado en {}", out.display());
                        web_finish(&out, &title, &wo, &src_dir);
                    }
                }
            }
            Err(e) => { eprintln!("Error al generar {}:\n{}", cmd, e); exit(1) }
        }
        return;
    }
    // `spk rs programa.sb` escribe el Rust en <nombre>_rs/ (`-o x.rs` elige el archivo, `--stdout` lo saca por
    // pantalla). Con `#@rs` en la primera línea además se compila y se ejecuta (`#@rs norun`: solo compila).
    let hdr_rs = if cmd == "run" { std::fs::read_to_string(file).ok().and_then(|c| c.lines().next().map(|l| l.split_whitespace().map(String::from).collect::<Vec<_>>())).filter(|w| w.first().is_some_and(|x| x == "#@rs")) } else { None };
    if cmd == "rs" || hdr_rs.is_some() {
        if std::fs::read_to_string(file).is_ok_and(|c| c.starts_with("#@spk3d")) { eprintln!("Los scripts de Spk3d necesitan la interfaz: no se traducen a Rust"); exit(1) }
        let a: Vec<String> = std::env::args().collect();
        let out = emit_rs::emit(&prog).unwrap_or_else(|e| { eprintln!("Error al generar Rust:\n{}", e); exit(1) });
        if cmd == "rs" && a.iter().any(|x| x == "--stdout") { print!("{}", out.code); return; }
        let explicit = if cmd == "rs" { a.iter().position(|x| x == "-o").and_then(|i| a.get(i + 1)) } else { None };
        // `--build`: compila y deja el ejecutable junto al `.sb`, sin ejecutarlo (lo usa F9 de lite-editor)
        let header = hdr_rs.or_else(|| a.iter().any(|x| x == "--build").then(|| vec!["#@rs".into(), "norun".into()]));
        build_rs(file, out, explicit.map(std::path::PathBuf::from), header);
        return;
    }
    // `spk kt programa.sb` escribe <nombre>_kt/ (programa y SbRuntime.kt); `-o x.kt` elige el archivo; `--stdout` lo saca todo junto
    if cmd == "kt" {
        let a: Vec<String> = std::env::args().collect();
        let fail = |e: String| -> ! { eprintln!("Error al generar Kotlin:\n{}", e); exit(1) };
        match a.iter().position(|x| x == "-o").and_then(|i| a.get(i + 1)) {
            Some(o) => {
                let (runtime, code) = emit_kt::emit_split(&prog, false).unwrap_or_else(|e| fail(e));
                std::fs::write(o, code).unwrap_or_else(|e| { eprintln!("No puedo escribir {}: {}", o, e); exit(1) });
                write_runtime(std::path::Path::new(o), "SbRuntime.kt", &runtime);
            }
            None if a.iter().any(|x| x == "--stdout") => print!("{}", emit_kt::emit(&prog).unwrap_or_else(|e| fail(e))),
            None => {
                let (runtime, code) = emit_kt::emit_split(&prog, false).unwrap_or_else(|e| fail(e));
                let out = target_file(file, "kt", "kt");
                std::fs::write(&out, code).unwrap_or_else(|e| { eprintln!("No puedo escribir {}: {}", out.display(), e); exit(1) });
                write_runtime(&out, "SbRuntime.kt", &runtime);
                println!("Kotlin generado en {}", out.parent().map(|d| d.display().to_string()).unwrap_or_default());
            }
        }
        return;
    }
    // `spk ktn programa.sb [-o carpeta]`: proyecto Gradle de Kotlin/Native (sin JVM al ejecutar) para Windows (mingwX64) y Linux (linuxX64).
    // ui.* usa spkui como librería (spkui.dll / libspkui.so, junto al exe o en SPKUI_DLL). Experimental: ver kt/native/.
    if cmd == "ktn" {
        let a: Vec<String> = std::env::args().collect();
        let (ui, code) = emit_kt::emit_split_native(&prog).unwrap_or_else(|e| { eprintln!("Error al generar Kotlin/Native:\n{}", e); exit(1) });
        let dir = match a.iter().position(|x| x == "-o").and_then(|i| a.get(i + 1)) {
            Some(o) => std::path::PathBuf::from(o),
            None => {
                let stem = std::path::Path::new(file).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "programa".into());
                std::path::Path::new(file).parent().map(|d| d.to_path_buf()).unwrap_or_default().join(format!("{}_ktn", stem))
            }
        };
        let w = |rel: &str, txt: &str| {
            let f = dir.join(rel);
            if let Some(d) = f.parent() { let _ = std::fs::create_dir_all(d); }
            std::fs::write(&f, txt).unwrap_or_else(|e| { eprintln!("No puedo escribir {}: {}", f.display(), e); exit(1) });
        };
        let nm = std::path::Path::new(file).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "programa".into());
        let nm: String = nm.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
        let nm = if nm.is_empty() || nm.chars().next().unwrap().is_ascii_digit() { format!("p{}", nm) } else { nm };
        w("src/nativeMain/kotlin/programa.kt", &code);
        w("src/nativeMain/kotlin/runtime_native.kt", NATIVE_RUNTIME);
        w("src/nativeMain/kotlin/native_compat.kt", NATIVE_COMPAT);
        w("src/linuxX64Main/kotlin/actual_linux.kt", NATIVE_ACTUAL_LINUX);
        w("src/mingwX64Main/kotlin/actual_mingw.kt", NATIVE_ACTUAL_MINGW);
        if !ui.is_empty() {
            w("src/nativeMain/kotlin/SbUi.kt", &ui);
            w("src/nativeMain/kotlin/spkui.kt", NATIVE_SPKUI);
            w("src/nativeMain/kotlin/host_native.kt", NATIVE_HOST);
            w("src/linuxX64Main/kotlin/spkui_linux.kt", NATIVE_SPKUI_LINUX);
            w("src/mingwX64Main/kotlin/spkui_mingw.kt", NATIVE_SPKUI_MINGW);
        }
        w("settings.gradle.kts", &format!("rootProject.name = \"{}\"\n", nm));
        w("gradle.properties", "org.gradle.parallel=false\norg.gradle.workers.max=1\nkotlin.native.ignoreDisabledTargets=true\nkotlin.code.style=official\n");
        w("build.gradle.kts", &format!("plugins {{ kotlin(\"multiplatform\") version \"2.2.20\" }}\nrepositories {{ mavenCentral() }}\nkotlin {{\n    compilerOptions {{\n        optIn.addAll(\"kotlinx.cinterop.ExperimentalForeignApi\", \"kotlin.time.ExperimentalTime\", \"kotlin.experimental.ExperimentalNativeApi\", \"kotlin.io.encoding.ExperimentalEncodingApi\", \"kotlin.concurrent.atomics.ExperimentalAtomicApi\")\n    }}\n    mingwX64 {{ binaries {{ executable {{ baseName = \"{n}\"; entryPoint = \"main\"{sub} }} }} }}\n    linuxX64 {{ binaries {{ executable {{ baseName = \"{n}\"; entryPoint = \"main\" }} }} }}\n}}\n", n = nm, sub = if ui.is_empty() { "" } else { "; linkerOpts(\"-Wl,--subsystem,windows\")" }));
        let (tarea, exe) = if cfg!(windows) { ("linkReleaseExecutableMingwX64", format!("build/bin/mingwX64/releaseExecutable/{}.exe", nm)) } else { ("linkReleaseExecutableLinuxX64", format!("build/bin/linuxX64/releaseExecutable/{}.kexe", nm)) };
        println!("Proyecto Kotlin/Native en {}\n  compilar:  gradle {}", dir.display(), tarea);
        if hdr_native {
            let Some(gradle) = find_gradle() else {
                eprintln!("No encuentro `gradle` (ni en el PATH ni en GRADLE_HOME). PATH que ve spk:\n{}", std::env::var("PATH").unwrap_or_default());
                exit(1);
            };
            match std::process::Command::new(&gradle).arg("-q").arg(tarea).current_dir(&dir).status() {
                Ok(s) if s.success() => {}
                Ok(s) => { eprintln!("Gradle ha fallado ({}), mira el error arriba. Proyecto en {}", s, dir.display()); exit(1); }
                Err(e) => { eprintln!("No se pudo ejecutar {}: {}", gradle, e); exit(1); }
            }
            let st = std::process::Command::new(dir.join(&exe)).current_dir(file_dir_of(file)).status();
            exit(st.map(|s| s.code().unwrap_or(0)).unwrap_or(1));
        }
        return;
    }
    if cmd == "check" {
        println!(
            "OK: {} structs, {} funciones",
            prog.structs.len(),
            prog.funcs.len()
        );
        return;
    }

    #[cfg(feature = "jit")]
    {
        if cmd != "interp" {
            match jit::compile(&prog) {
                Ok(j) => {
                    jit::run(&j);
                    return;
                }
                Err(why) => {
                    // se avisa siempre: el intérprete puede ser decenas de veces más lento
                    if std::env::var("SPORK_QUIET").is_err() {
                        eprintln!("(aviso: sin JIT, irá más lento. {})", why);
                    }
                }
            }
        }
    }

    if let Err(e) = interp::run(&prog) {
        eprintln!("Error de ejecución: {}", e);
        exit(1);
    }
}

/// carpeta del programa (donde están sus assets)
fn prog_dir(file: &str) -> std::path::PathBuf {
    std::path::Path::new(file).parent().map(|p| if p.as_os_str().is_empty() { std::path::PathBuf::from(".") } else { p.to_path_buf() }).unwrap_or_else(|| std::path::PathBuf::from("."))
}

/// lo que va después de escribir la página: PWA (manifest + service worker) y servidor, si se pidieron
fn web_finish(page: &std::path::Path, title: &str, wo: &web_opts::Opts, src_dir: &std::path::Path) {
    if wo.pwa { if let Err(e) = web_opts::pwa_write(page, title, wo, src_dir) { eprintln!("{}", e); exit(1); } }
    if wo.serve { web_opts::serve(page.parent().unwrap_or(std::path::Path::new(".")), wo); }
}

/// `spk serve <programa.sb | carpeta | pagina.html> [--port N] [--host H] [--pwa] [--single] [--open] [--theme #rrggbb]`
#[cfg(not(target_arch = "wasm32"))]
fn serve_cli(args: &[String]) {
    use std::path::Path;
    let fail = |m: String| -> ! { eprintln!("{}", m); exit(1) };
    let rest: Vec<String> = args[1..].to_vec();
    let mut input: Option<String> = None; let mut i = 0;
    while i < rest.len() {
        let a = rest[i].trim_start_matches("--");
        if matches!(a, "port" | "host" | "theme") { i += 2; continue; }
        if !rest[i].starts_with("--") && !rest[i].contains('=') && input.is_none() { input = Some(rest[i].clone()); }
        i += 1;
    }
    let Some(input) = input else { fail("Uso: spk serve <programa.sb | carpeta | pagina.html> [--port N] [--host 0.0.0.0] [--pwa] [--single] [--open] [--theme #rrggbb]".into()) };
    let mut wo = web_opts::Opts::parse(&rest);
    let p = Path::new(&input);
    if p.is_dir() { web_opts::serve(p, &wo); }
    if !p.exists() { fail(format!("No existe {}", input)); }
    let ext = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    if ext != "sb" { web_opts::serve(&prog_dir(&input), &wo); }
    let prog = compile(&input);
    let title = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let src_dir = prog_dir(&input);
    let kind = if wo.single { emit_ts::Out::Html } else { emit_ts::Out::HtmlAssets };
    let mut code = emit_ts::emit_opts(&prog, kind, &title, false).unwrap_or_else(|e| fail(format!("Error al generar html:\n{}", e)));
    if wo.single { code = web_opts::embed_assets(code, &src_dir); }
    if wo.pwa { code = web_opts::pwa_patch(code, &wo, web_opts::has_icon_png(&src_dir)); }
    let out = target_file(&input, "html", "html");
    if !wo.single { copy_program_assets(&input, &out, &code); }
    std::fs::write(&out, &code).unwrap_or_else(|e| fail(format!("No puedo escribir {}: {}", out.display(), e)));
    if matches!(kind, emit_ts::Out::HtmlAssets) { write_web_assets(&out, &code); }
    wo.serve = true;
    web_finish(&out, &title, &wo, &src_dir);
}

/// `<carpeta del .sb>/<nombre>_<destino>/<nombre>.<ext>`, creando la carpeta
/// escribe el Rust (un `.rs`, o un proyecto de cargo si necesita dependencias) y, con `#@rs`, lo compila y ejecuta
const BUILD_ICON: &str = r#"fn main() {
    println!("cargo:rerun-if-changed=app.ico");
    #[cfg(windows)]
    {
        let mut res = winres::WindowsResource::new();
        res.set_icon("app.ico");
        if let Err(e) = res.compile() {
            println!("cargo:warning=no se pudo incrustar el icono: {e}");
        }
    }
}
"#;

/// Icono del programa (`icon.png` / `icon.ico` junto al `.sb` o en `assets/`), como (PNG, ICO).
/// Si solo está uno de los dos, el otro sale de él cuando se puede.
fn app_icons(src: &std::path::Path) -> (Option<Vec<u8>>, Option<Vec<u8>>) {
    let read = |names: [&str; 2]| names.iter().find_map(|n| std::fs::read(src.with_file_name(n)).ok());
    let png = read(["icon.png", "assets/icon.png"]).filter(|p| p.starts_with(b"\x89PNG") && p.len() > 24);
    let ico = read(["icon.ico", "assets/icon.ico"]);
    let from_ico = || ico.as_deref().and_then(png_in_ico);
    let from_png = || png.as_deref().and_then(ico_of_png);
    (png.clone().or_else(from_ico), ico.clone().or_else(from_png))
}

/// la imagen PNG más grande que lleve un `.ico`
fn png_in_ico(ico: &[u8]) -> Option<Vec<u8>> {
    let le = |i: usize, n: usize| ico.get(i..i + n).map(|b| b.iter().rev().fold(0usize, |a, &x| a * 256 + x as usize));
    (0..le(4, 2)?)
        .filter_map(|k| {
            let e = 6 + 16 * k;
            let (len, at) = (le(e + 8, 4)?, le(e + 12, 4)?);
            let data = ico.get(at..at.checked_add(len)?)?;
            let width = match le(e, 1)? { 0 => 256, w => w };
            data.starts_with(b"\x89PNG").then_some((width, data))
        })
        .max_by_key(|(w, _)| *w)
        .map(|(_, d)| d.to_vec())
}

/// envuelve un PNG de hasta 256x256 en un `.ico`
fn ico_of_png(png: &[u8]) -> Option<Vec<u8>> {
    let dim = |i: usize| png.get(i..i + 4).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]));
    let (w, h) = (dim(16)?, dim(20)?);
    if w > 256 || h > 256 {
        eprintln!("Aviso: icon.png mide {}x{}; para el icono del .exe usa uno de 256x256 o menos, o un icon.ico", w, h);
        return None;
    }
    let mut ico = vec![0, 0, 1, 0, 1, 0, w as u8, h as u8, 0, 0, 1, 0, 32, 0];
    ico.extend((png.len() as u32).to_le_bytes());
    ico.extend(22u32.to_le_bytes());
    ico.extend_from_slice(png);
    Some(ico)
}

fn build_rs(file: &str, out: emit_rs::Output, explicit: Option<std::path::PathBuf>, header: Option<Vec<String>>) {
    let write = |p: &std::path::Path, t: &str| std::fs::write(p, t).unwrap_or_else(|e| { eprintln!("No puedo escribir {}: {}", p.display(), e); exit(1) });
    let cargo = !out.deps.is_empty();
    let src = explicit.unwrap_or_else(|| {
        let f = target_file(file, "rs", "rs");
        if !cargo { return f; }
        let dir = f.parent().unwrap().join("src");
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| { eprintln!("No puedo crear {}: {}", dir.display(), e); exit(1) });
        dir.join("main.rs")
    });
    let source = std::fs::canonicalize(file).map(|p| p.to_string_lossy().trim_start_matches(r"\\?\").to_string()).unwrap_or_else(|_| file.to_string());
    write(&src, &out.code.replace("__SB_SOURCE__", &format!("{:?}", source)));
    let manifest = src.parent().and_then(|d| d.parent()).map(|d| d.join("Cargo.toml"));
    // con ventana, todos los programas comparten `target/rs_apps` para compilar `spkui` una sola vez
    let name: String = std::path::Path::new(file).file_stem().map(|s| s.to_string_lossy().chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' }).collect()).unwrap_or_default();
    let name = format!("sb_{}", name);
    let shared = out.ui.then(|| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target").join("rs_apps"));
    if cargo {
        // mismas versiones que las de spk
        if let (true, Some(dir)) = (out.ui, manifest.as_ref().and_then(|m| m.parent())) {
            let lock = dir.join("Cargo.lock");
            if !lock.exists() { let _ = std::fs::copy(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.lock"), lock); }
        }
        let mut toml = format!("[package]\nname = \"{}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n{}\n\n[profile.release]\noverflow-checks = true\n\n[workspace]\n", name, out.deps.join("\n"));
        // en Windows el icono va dentro del .exe
        if let (Some(dir), true) = (manifest.as_ref().and_then(|m| m.parent()), src.ends_with("src/main.rs")) {
            let _ = std::fs::remove_file(dir.join("build.rs"));
            let _ = std::fs::remove_file(dir.join("app.ico"));
            if let Some(ico) = app_icons(std::path::Path::new(file)).1 {
                if std::fs::write(dir.join("app.ico"), ico).is_ok() {
                    write(&dir.join("build.rs"), BUILD_ICON);
                    toml += "\n[target.'cfg(windows)'.build-dependencies]\nwinres = \"0.1\"\n";
                }
            }
        }
        match &manifest { Some(m) if src.ends_with("src/main.rs") => write(m, &toml), _ => eprintln!("Aviso: necesita estas dependencias de cargo:\n{}", out.deps.join("\n")) }
    }
    let Some(header) = header else { println!("Rust generado en {}", src.display()); return; };
    let mut c;
    let exe;
    if cargo {
        c = std::process::Command::new("cargo");
        c.args(["build", "--release", "--manifest-path"]).arg(manifest.as_ref().unwrap());
        let target = match &shared {
            Some(t) => { c.env("CARGO_TARGET_DIR", t); t.clone() }
            None => manifest.as_ref().unwrap().with_file_name("target"),
        };
        exe = target.join("release").join(format!("{}{}", name, std::env::consts::EXE_SUFFIX));
    } else {
        exe = src.with_extension(std::env::consts::EXE_EXTENSION);
        c = std::process::Command::new("rustc");
        c.args(["--edition", "2021", "-O", "-C", "overflow-checks=on", "-o"]).arg(&exe).arg(&src);
    }
    eprintln!("Compilando el Rust{}...", if cargo { " con cargo (la primera vez puede tardar varios minutos)" } else { "" });
    match c.status() {
        Ok(s) if s.success() => {}
        Ok(_) => { eprintln!("No se ha podido compilar {}", src.display()); exit(1) }
        Err(e) => { eprintln!("No encuentro rustc/cargo ({}). El código está en {}", e, src.display()); exit(1) }
    }
    // el ejecutable se deja junto al `.sb`
    let beside = std::path::Path::new(file).with_extension(std::env::consts::EXE_EXTENSION);
    let exe = match if beside == std::path::Path::new(file) { Ok(0) } else { std::fs::copy(&exe, &beside) } {
        Ok(n) if n > 0 => beside,
        Ok(_) => exe,
        Err(e) => { eprintln!("Aviso: no puedo dejar el ejecutable en {} ({}); ¿está abierto?", beside.display(), e); exe }
    };
    eprintln!("Ejecutable: {}", exe.display());
    if header.iter().any(|w| w == "norun") { return; }
    let exe = std::fs::canonicalize(&exe).unwrap_or(exe);
    let status = std::process::Command::new(&exe).args(native::args()).status();
    match status { Ok(s) => exit(s.code().unwrap_or(1)), Err(e) => { eprintln!("No puedo ejecutar {}: {}", exe.display(), e); exit(1) } }
}

fn target_file(file: &str, target: &str, ext: &str) -> std::path::PathBuf {
    let src = std::path::Path::new(file);
    let name = src.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "programa".into());
    let dir = src.with_file_name(format!("{}_{}", name, target));
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| { eprintln!("No puedo crear {}: {}", dir.display(), e); exit(1) });
    dir.join(format!("{}.{}", name, ext))
}

/// copia a la carpeta de la página las imágenes y sonidos del programa (assets/, img/, sound/, snd/)
fn copy_program_assets(file: &str, page: &std::path::Path, code: &str) {
    fn copy(from: &std::path::Path, to: &std::path::Path, code: &str) -> std::io::Result<()> {
        std::fs::create_dir_all(to)?;
        for e in std::fs::read_dir(from)? {
            let e = e?;
            if e.file_type()?.is_dir() { copy(&e.path(), &to.join(e.file_name()), code)?; continue; }
            // el compilador del navegador (sb2js.js) y los .sb no van con una página ya compilada, salvo que los nombre
            let n = e.file_name().to_string_lossy().to_string();
            if (n == "sb2js.js" || n.ends_with(".sb")) && !code.contains(&n) { continue; }
            std::fs::copy(e.path(), to.join(e.file_name()))?;
        }
        Ok(())
    }
    let dest = page.parent().map(|p| p.to_path_buf()).unwrap_or_default();
    for sub in ["assets", "img", "sound", "snd"] {
        let from = std::path::Path::new(file).with_file_name(sub);
        if from.is_dir() {
            if let Err(e) = copy(&from, &dest.join(sub), code) { eprintln!("No puedo copiar {}: {}", from.display(), e); }
        }
    }
}

/// escribe el runtime junto al programa generado y devuelve su ruta
fn write_runtime(program: &std::path::Path, name: &str, code: &str) -> std::path::PathBuf {
    let path = program.with_file_name(name);
    std::fs::write(&path, code).unwrap_or_else(|e| { eprintln!("No puedo escribir {}: {}", path.display(), e); exit(1) });
    path
}

fn html_title(html: &str) -> Option<String> {
    let low = html.to_lowercase();
    let a = low.find("<title>")? + 7;
    let b = low[a..].find("</title>")? + a;
    let t = html[a..b].trim();
    if t.is_empty() { None } else { Some(t.to_string()) }
}


// ---------------------------------------------------------------------------------------------
// #@kt-and: proyecto Gradle + emulador de Android Studio
// ---------------------------------------------------------------------------------------------
fn android_sdk() -> Option<std::path::PathBuf> {
    let mut c: Vec<std::path::PathBuf> = vec![];
    for v in ["ANDROID_HOME", "ANDROID_SDK_ROOT"] { if let Ok(x) = std::env::var(v) { c.push(x.trim_matches('"').into()); } }
    if let Ok(x) = std::env::var("LOCALAPPDATA") { c.push(std::path::Path::new(&x).join("Android/Sdk")); }
    if let Ok(h) = std::env::var("HOME") { c.push(std::path::Path::new(&h).join("Android/Sdk")); c.push(std::path::Path::new(&h).join("Library/Android/sdk")); }
    c.into_iter().find(|p| p.join("platform-tools").is_dir())
}

fn tool_in(dir: &std::path::Path, name: &str) -> std::path::PathBuf {
    let exe = if cfg!(windows) { format!("{}.exe", name) } else { name.to_string() };
    dir.join(exe)
}

/// primer comando de la lista que responde a `-version`/`--version` (por PATH), o el de GRADLE_HOME
fn find_gradle() -> Option<String> {
    let names: &[&str] = if cfg!(windows) { &["gradle.bat", "gradle.exe", "gradle"] } else { &["gradle"] };
    let mut cands: Vec<String> = names.iter().map(|s| s.to_string()).collect();
    if let Ok(h) = std::env::var("GRADLE_HOME") { for n in names { cands.push(std::path::Path::new(h.trim_matches('"')).join("bin").join(n).to_string_lossy().to_string()); } }
    for c in cands {
        if std::process::Command::new(&c).arg("-v").stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status().map(|s| s.success()).unwrap_or(false) { return Some(c); }
    }
    None
}

fn copy_dir(from: &std::path::Path, to: &std::path::Path) {
    let _ = std::fs::create_dir_all(to);
    if let Ok(rd) = std::fs::read_dir(from) {
        for e in rd.flatten() {
            let (p, t) = (e.path(), to.join(e.file_name()));
            if p.is_dir() { copy_dir(&p, &t); } else { let _ = std::fs::copy(&p, &t); }
        }
    }
}

const AND_NOUI_ACTIVITY: &str = r#"package app.spork

import android.app.Activity
import android.os.Bundle
import android.util.Log
import android.widget.ScrollView
import android.widget.TextView

class MainActivity : Activity() {
    override fun onCreate(b: Bundle?) {
        super.onCreate(b)
        SbDevice.install(this)
        val tv = TextView(this); tv.textSize = 14f; tv.setPadding(24, 24, 24, 24)
        val sv = ScrollView(this); sv.addView(tv); setContentView(sv)
        sb_hook = { t -> Log.i("spork", t.trimEnd('\n')); runOnUiThread { tv.append(t) } }
        Thread { sbMain() }.start()
        // Android 13+: con targetSdk 36 el gesto «atrás» ya no pasa por onBackPressed
        if (android.os.Build.VERSION.SDK_INT >= 33) {
            onBackInvokedDispatcher.registerOnBackInvokedCallback(android.window.OnBackInvokedDispatcher.PRIORITY_DEFAULT) { moveTaskToBack(true) }
        }
    }

    @Deprecated("Deprecated in Java")
    @Suppress("DEPRECATION")
    override fun onBackPressed() { if (SbOs.inBackground) moveTaskToBack(true) else super.onBackPressed() }
}
"#;

const SB_DEVICE: &str = include_str!("../kt/SbDevice.kt");

const UI_COMPOSE: &str = include_str!("../kt/ui_compose.kt");
const ACTIVITY_WEB: &str = include_str!("../kt/MainActivity.kt");
const ACTIVITY_COMPOSE: &str = include_str!("../kt/MainActivityCompose.kt");

// Kotlin que genera wry para `libspkui.so` (paquete app.spork): tiene que corresponder a la .so de android-libs/
const WRY_KT: &[(&str, &str)] = &[
    ("Ipc.kt", include_str!("../kt/wry/Ipc.kt")),
    ("Logger.kt", include_str!("../kt/wry/Logger.kt")),
    ("PermissionHelper.kt", include_str!("../kt/wry/PermissionHelper.kt")),
    ("Rust.kt", include_str!("../kt/wry/Rust.kt")),
    ("RustWebChromeClient.kt", include_str!("../kt/wry/RustWebChromeClient.kt")),
    ("RustWebView.kt", include_str!("../kt/wry/RustWebView.kt")),
    ("RustWebViewClient.kt", include_str!("../kt/wry/RustWebViewClient.kt")),
    ("WryActivity.kt", include_str!("../kt/wry/WryActivity.kt")),
];
const ANDROID_ABIS: [&str; 2] = ["x86_64", "arm64-v8a"];

/// carpeta con `<abi>/libspkui.so` para Android: SPKUI_ANDROID, o `android-libs` junto a spk o en la carpeta del código
fn android_libs() -> Option<std::path::PathBuf> {
    let mut c: Vec<std::path::PathBuf> = vec![];
    if let Ok(x) = std::env::var("SPKUI_ANDROID") { c.push(x.trim_matches('"').into()); }
    if let Some(d) = std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.to_path_buf())) { c.push(d.join("android-libs")); }
    c.push(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("android-libs"));
    c.into_iter().find(|p| ANDROID_ABIS.iter().any(|a| p.join(a).join("libspkui.so").is_file()))
}

fn is_generated_kt(f: &std::path::Path) -> bool { std::fs::read_to_string(f).map(|t| t.starts_with("// Generado por `spk`")).unwrap_or(false) }

/// librerías de Kotlin del programa: `#@jar ruta.jar` (relativa al `.sb`) y `#@maven grupo:artefacto:versión`
struct KtLibs { jars: Vec<std::path::PathBuf>, maven: Vec<String> }

impl KtLibs {
    fn read(file: &str) -> KtLibs {
        let src = std::fs::read_to_string(file).unwrap_or_default();
        let dir = std::path::Path::new(file).parent().map(|d| d.to_path_buf()).unwrap_or_default();
        let mut l = KtLibs { jars: vec![], maven: vec![] };
        for line in src.lines().map(str::trim) {
            if let Some(j) = line.strip_prefix("#@jar ") {
                let p = dir.join(j.trim().trim_matches('"'));
                if !p.is_file() { eprintln!("#@jar: no existe {}", p.display()); exit(1) }
                l.jars.push(std::path::absolute(&p).unwrap_or(p));
            } else if let Some(m) = line.strip_prefix("#@maven ") {
                let m = m.trim().trim_matches('"');
                if m.split(':').count() < 3 || !m.chars().all(|c| c.is_ascii_alphanumeric() || ".:-_+@".contains(c)) { eprintln!("#@maven: se espera grupo:artefacto:versión, no «{}»", m); exit(1) }
                l.maven.push(m.to_string());
            }
        }
        l
    }

    /// líneas para el bloque `dependencies` de Gradle
    fn gradle(&self) -> String {
        let jars = self.jars.iter().map(|j| format!("    implementation(files(\"{}\"))\n", j.to_string_lossy().replace('\\', "/").replace('$', "\\$")));
        let maven = self.maven.iter().map(|m| format!("    implementation(\"{}\")\n", m));
        jars.chain(maven).collect()
    }
}

/// `#@kt` con `#@maven`: proyecto Gradle de consola o ventana (spkui), sin Compose
fn gradle_jvm(file: &str, prog: &ast::Program, libs: &KtLibs, run: bool) {
    let (runtime, code) = emit_kt::emit_split(prog, false).unwrap_or_else(|e| { eprintln!("Error al generar Kotlin:\n{}", e); exit(1) });
    let src = std::path::Path::new(file);
    let name: String = src.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "app".into());
    let dir = src.with_file_name(format!("{}_gradle", name));
    let w = |rel: &str, body: &str| { let f = dir.join(rel); if let Some(p) = f.parent() { let _ = std::fs::create_dir_all(p); } std::fs::write(&f, body).unwrap_or_else(|e| { eprintln!("No puedo escribir {}: {}", f.display(), e); exit(1) }); };
    w("settings.gradle.kts", "pluginManagement {\n    repositories { mavenCentral(); gradlePluginPortal() }\n}\ndependencyResolutionManagement {\n    repositories { mavenCentral(); google() }\n}\nrootProject.name = \"spk-kt\"\n");
    w("gradle.properties", "org.gradle.jvmargs=-Xmx2g -Dfile.encoding=UTF-8\n");
    w("build.gradle.kts", &format!("plugins {{\n    kotlin(\"jvm\") version \"2.2.10\"\n    application\n}}\n\ndependencies {{\n{}}}\n\napplication {{\n    mainClass.set(\"SbMain\")\n}}\n", libs.gradle()));
    w("src/main/kotlin/Program.kt", &format!("@file:JvmName(\"SbMain\")\n{}", code));
    w("src/main/kotlin/SbRuntime.kt", &runtime);
    println!("Proyecto Gradle en {}", dir.display());
    if !run { return; }
    let Some(gradle) = find_gradle() else {
        eprintln!("`#@maven` necesita `gradle` (en el PATH o en GRADLE_HOME) para descargar las librerías. El proyecto está en {}", dir.display());
        exit(1)
    };
    println!("Compilando con Gradle (la primera vez descarga dependencias y tarda)…");
    let assets = std::path::absolute(src).ok().and_then(|p| p.parent().map(|d| d.to_path_buf())).unwrap_or_else(|| ".".into());
    // las comillas protegen los argumentos con espacios; `run` los pasa al programa
    let args: Vec<String> = std::env::args().skip(3).map(|a| format!("'{}'", a.replace('\'', ""))).collect();
    let mut c = std::process::Command::new(&gradle);
    c.arg("-p").arg(&dir).args(["run", "--quiet", "--console=plain"]).env("SPK_ASSET_DIR", assets);
    if !args.is_empty() { c.arg(format!("--args={}", args.join(" "))); }
    if let Ok(me) = std::env::current_exe() { c.env("SPK_EXE", me); }
    exit(c.status().ok().and_then(|s| s.code()).unwrap_or(1));
}

const MAIN_DESKTOP: &str = include_str!("../kt/MainDesktop.kt");
const NATIVE_RUNTIME: &str = include_str!("../kt/native/runtime_native.kt");
const NATIVE_COMPAT: &str = include_str!("../kt/native/native_compat.kt");
const NATIVE_ACTUAL_LINUX: &str = include_str!("../kt/native/actual_linux.kt");
const NATIVE_ACTUAL_MINGW: &str = include_str!("../kt/native/actual_mingw.kt");
const NATIVE_SPKUI: &str = include_str!("../kt/native/spkui.kt");
const NATIVE_HOST: &str = include_str!("../kt/native/host_native.kt");
const NATIVE_SPKUI_LINUX: &str = include_str!("../kt/native/spkui_linux.kt");
const NATIVE_SPKUI_MINGW: &str = include_str!("../kt/native/spkui_mingw.kt");

/// `#@kt compose`: el mismo Kotlin y el mismo SbUi.kt que en Android, en un proyecto de Compose para escritorio
fn desktop_compose(file: &str, prog: &ast::Program, run: bool) {
    let (runtime, code) = emit_kt::emit_split_compose(prog).unwrap_or_else(|e| { eprintln!("Error al generar Kotlin:\n{}", e); exit(1) });
    let has_ui = code.contains("sbui_");
    let src = std::path::Path::new(file);
    let name: String = src.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "app".into());
    let dir = src.with_file_name(format!("{}_compose", name));
    let w = |rel: &str, body: &str| { let f = dir.join(rel); if let Some(p) = f.parent() { let _ = std::fs::create_dir_all(p); } std::fs::write(&f, body).unwrap_or_else(|e| { eprintln!("No puedo escribir {}: {}", f.display(), e); exit(1) }); };
    let pack = |code: &str| format!("package app.spork\n\n{}", code);
    w("settings.gradle.kts", "pluginManagement {\n    repositories { google(); mavenCentral(); gradlePluginPortal() }\n}\ndependencyResolutionManagement {\n    repositories { google(); mavenCentral() }\n}\nrootProject.name = \"spk-compose\"\n");
    w("gradle.properties", "org.gradle.jvmargs=-Xmx2g -Dfile.encoding=UTF-8\n");
    let libs = KtLibs::read(file).gradle();
    let (plugins, deps) = if has_ui {
        ("    id(\"org.jetbrains.kotlin.plugin.compose\") version \"2.2.10\"\n    id(\"org.jetbrains.compose\") version \"1.8.2\"\n",
         format!("dependencies {{\n    implementation(compose.desktop.currentOs)\n    implementation(compose.material3)\n{}}}\n\n", libs))
    } else { ("", if libs.is_empty() { String::new() } else { format!("dependencies {{\n{}}}\n\n", libs) }) };
    w("build.gradle.kts", &format!("plugins {{\n    kotlin(\"jvm\") version \"2.2.10\"\n{}    application\n}}\n\n{}application {{\n    mainClass.set(\"app.spork.MainKt\")\n}}\n", plugins, deps));
    w("src/main/kotlin/app/spork/Program.kt", &pack(&code));
    w("src/main/kotlin/app/spork/SbRuntime.kt", &pack(&runtime));
    w("src/main/kotlin/app/spork/Main.kt", if has_ui { MAIN_DESKTOP } else { "package app.spork\n\nfun main(args: Array<String>) = sbMain(args)\n" });
    if has_ui { w("src/main/kotlin/app/spork/SbUi.kt", UI_COMPOSE); } else { let _ = std::fs::remove_file(dir.join("src/main/kotlin/app/spork/SbUi.kt")); }
    println!("Proyecto Compose de escritorio en {}", dir.display());
    if !run { return; }
    let Some(gradle) = find_gradle() else {
        eprintln!("No encuentro `gradle` (ni en el PATH ni en GRADLE_HOME). Instálalo o abre {} en IntelliJ / Android Studio y ejecuta la tarea «run».", dir.display());
        return;
    };
    println!("Compilando con Gradle (la primera vez descarga dependencias y tarda)…");
    let assets = std::path::absolute(src).ok().and_then(|p| p.parent().map(|d| d.to_path_buf())).unwrap_or_else(|| ".".into());
    let st = std::process::Command::new(&gradle).arg("-p").arg(&dir).args(["run", "--quiet", "--console=plain"]).env("SPK_ASSET_DIR", assets).status();
    exit(st.ok().and_then(|s| s.code()).unwrap_or(1));
}

fn android_run(file: &str, source: &str, kt_code: &str, runtime: &str, has_ui: bool, compose: bool) {
    let src = std::path::Path::new(file);
    let name: String = src.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "app".into());
    let ident: String = name.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '_' }).collect();
    let app_id = format!("app.spork.{}", if ident.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(true) { format!("a{}", ident) } else { ident });
    let dir = src.with_file_name(format!("{}_android", name));
    let Some(sdk) = android_sdk() else {
        eprintln!("No encuentro el SDK de Android. Define ANDROID_HOME (normalmente C:\\Users\\<tú>\\AppData\\Local\\Android\\Sdk). El proyecto no se ha creado.");
        return;
    };

    // con ventana (sin compose) la pone spkui: hace falta su .so
    let spkui = has_ui && !compose;
    let libs = if spkui {
        let Some(l) = android_libs() else {
            eprintln!("No encuentro libspkui.so para Android. Copia la carpeta android-libs junto a spk o define SPKUI_ANDROID. El proyecto no se ha creado.");
            return;
        };
        Some(l)
    } else { None };

    // --- proyecto Gradle (mismas versiones que spkui-android) ---
    let w = |rel: &str, body: &str| { let f = dir.join(rel); if let Some(p) = f.parent() { let _ = std::fs::create_dir_all(p); } std::fs::write(&f, body).unwrap_or_else(|e| { eprintln!("No puedo escribir {}: {}", f.display(), e); exit(1) }); };
    w("settings.gradle.kts", "pluginManagement {\n    repositories { google(); mavenCentral(); gradlePluginPortal() }\n}\ndependencyResolutionManagement {\n    repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)\n    repositories { google(); mavenCentral() }\n}\nrootProject.name = \"spk-app\"\ninclude(\":app\")\n");
    let ui_compose = has_ui && compose;
    let plugin_root = if ui_compose { "    id(\"org.jetbrains.kotlin.plugin.compose\") version \"2.2.10\" apply false\n" } else { "" };
    w("build.gradle.kts", &format!("plugins {{\n    id(\"com.android.application\") version \"9.5.2\" apply false\n    id(\"org.jetbrains.kotlin.android\") version \"2.2.10\" apply false\n{}}}\n", plugin_root));
    let plugin_app = if ui_compose { "    id(\"org.jetbrains.kotlin.plugin.compose\")\n" } else { "" };
    let features = if ui_compose { "    buildFeatures {\n        compose = true\n    }\n" } else { "" };
    let deps = if ui_compose {
        "    implementation(platform(\"androidx.compose:compose-bom:2025.05.00\"))\n    implementation(\"androidx.compose.ui:ui\")\n    implementation(\"androidx.compose.foundation:foundation\")\n    implementation(\"androidx.compose.material3:material3\")\n    implementation(\"androidx.activity:activity-compose:1.10.1\")\n"
    } else { "    implementation(\"androidx.webkit:webkit:1.12.1\")\n" };
    let abis: Vec<&str> = libs.iter().flat_map(|l| ANDROID_ABIS.into_iter().filter(move |a| l.join(a).join("libspkui.so").is_file())).collect();
    let (features, deps) = if spkui {
        (format!("    defaultConfig {{ ndk {{ abiFilters += listOf({}) }} }}\n    buildFeatures {{ buildConfig = true }}\n", abis.iter().map(|a| format!("\"{}\"", a)).collect::<Vec<_>>().join(", ")),
         "    implementation(\"androidx.core:core-ktx:1.15.0\")\n    implementation(\"androidx.appcompat:appcompat:1.7.0\")\n    implementation(\"androidx.webkit:webkit:1.12.1\")\n    implementation(\"androidx.lifecycle:lifecycle-process:2.8.7\")\n")
    } else { (features.to_string(), deps) };
    let deps = format!("{}{}", deps, KtLibs::read(file).gradle());
    w("gradle.properties", "org.gradle.jvmargs=-Xmx2g -Dfile.encoding=UTF-8\nandroid.useAndroidX=true\nkotlin.code.style=official\nandroid.nonTransitiveRClass=true\nandroid.defaults.buildfeatures.resvalues=true\nandroid.sdk.defaultTargetSdkToCompileSdkIfUnset=false\nandroid.enableAppCompileTimeRClass=false\nandroid.usesSdkInManifest.disallowed=false\nandroid.uniquePackageNames=false\nandroid.dependency.useConstraints=true\nandroid.r8.strictFullModeForKeepRules=false\nandroid.r8.optimizedResourceShrinking=false\nandroid.builtInKotlin=false\nandroid.newDsl=false\n");
    w("local.properties", &format!("sdk.dir={}\n", sdk.to_string_lossy().replace('\\', "\\\\").replace(':', "\\:")));
    w("app/build.gradle.kts", &format!("plugins {{\n    id(\"com.android.application\")\n    id(\"org.jetbrains.kotlin.android\")\n{}}}\n\nandroid {{\n    namespace = \"app.spork\"\n    compileSdk = 36\n    defaultConfig {{\n        applicationId = \"{}\"\n        minSdk = 26\n        targetSdk = 36\n        versionCode = 1\n        versionName = \"1.0\"\n    }}\n    compileOptions {{\n        sourceCompatibility = JavaVersion.VERSION_17\n        targetCompatibility = JavaVersion.VERSION_17\n    }}\n{}}}\n\nkotlin {{\n    compilerOptions {{\n        jvmTarget.set(org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17)\n    }}\n}}\n\ndependencies {{\n{}}}\n", plugin_app, app_id, features, deps));
    // ui.camera / ui.mic: sin declarar el permiso, Android lo niega sin preguntar
    let mut media = String::new();
    let uses = |p: &str| kt_code.contains(&format!("\"{}\", ", p));
    let mut perms: Vec<&str> = vec![];
    if uses("camera") { perms.push("CAMERA"); }
    if uses("mic") { perms.extend(["RECORD_AUDIO", "MODIFY_AUDIO_SETTINGS"]); }
    // os.*: se deduce de las llamadas; `#@perm` declara lo que usa la página y spk no puede ver
    let declared: Vec<&str> = source.lines().filter_map(|l| l.trim().strip_prefix("#@perm ")).flat_map(str::split_whitespace).collect();
    for d in &declared {
        match *d {
            "camara" | "cámara" => perms.push("CAMERA"),
            "micro" => perms.extend(["RECORD_AUDIO", "MODIFY_AUDIO_SETTINGS"]),
            "gps" | "vibrar" => {}
            x if x.starts_with("android.permission.") && x.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_') => perms.push(&x["android.permission.".len()..]),
            x => eprintln!("Aviso: `#@perm {}` no se reconoce (gps, camara, micro, vibrar o android.permission.…)", x),
        }
    }
    let background = kt_code.contains("nat_os_background(");
    if background || kt_code.contains("nat_os_gps_start(") || declared.contains(&"gps") { perms.extend(["ACCESS_COARSE_LOCATION", "ACCESS_FINE_LOCATION"]); }
    if kt_code.contains("nat_os_vibrate(") || declared.contains(&"vibrar") { perms.push("VIBRATE"); }
    if background { perms.extend(["FOREGROUND_SERVICE", "FOREGROUND_SERVICE_LOCATION", "WAKE_LOCK", "POST_NOTIFICATIONS"]); }
    perms.sort_unstable();
    perms.dedup();
    let service = if background { "        <service android:name=\"app.spork.SbService\" android:exported=\"false\" android:foregroundServiceType=\"location\" />\n" } else { "" };
    // una Activity recreada arrancaría otro programa: en segundo plano dura mucho y hay que evitarlo
    let changes = if background { "orientation|screenSize|keyboardHidden|keyboard|smallestScreenSize|screenLayout|uiMode|density\" android:launchMode=\"singleTask" } else { "orientation|screenSize|keyboardHidden" };
    for p in perms { media.push_str(&format!("    <uses-permission android:name=\"android.permission.{}\" />\n", p)); }
    if uses("camera") { media.push_str("    <uses-feature android:name=\"android.hardware.camera\" android:required=\"false\" />\n"); }
    // el icono de la app: el mismo `icon.png` / `icon.ico` que usa la ventana
    let res_icon = dir.join("app/src/main/res/drawable-nodpi/ic_launcher.png");
    let _ = std::fs::remove_file(&res_icon);
    let (png, ico) = app_icons(src);
    let launcher = match png {
        Some(png) => {
            let _ = std::fs::create_dir_all(res_icon.with_file_name(""));
            if let Err(e) = std::fs::write(&res_icon, png) { eprintln!("No puedo escribir el icono {}: {}", res_icon.display(), e); exit(1) }
            " android:icon=\"@drawable/ic_launcher\""
        }
        None => {
            if ico.is_some() { eprintln!("Aviso: icon.ico no lleva ninguna imagen PNG; para el icono del APK pon también un icon.png"); }
            ""
        }
    };
    w("app/src/main/AndroidManifest.xml", &format!("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<manifest xmlns:android=\"http://schemas.android.com/apk/res/android\">\n    <uses-permission android:name=\"android.permission.INTERNET\" />\n{}    <application android:label=\"{}\" android:allowBackup=\"false\"{}{} android:theme=\"{}\">\n        <activity android:name=\"app.spork.MainActivity\" android:exported=\"true\" android:configChanges=\"{}\">\n            <intent-filter>\n                <action android:name=\"android.intent.action.MAIN\" />\n                <category android:name=\"android.intent.category.LAUNCHER\" />\n            </intent-filter>\n{}        </activity>\n{}    </application>\n</manifest>\n", media, name.replace('&', "y").replace('<', ""), launcher,
        // con ui.web la página puede conectar con un servidor de la red local (`ws://`, `http://`), que va sin cifrar
        if spkui || kt_code.contains("sbui_ui_web(") { " android:usesCleartextTraffic=\"true\"" } else { "" },
        if spkui { "@style/Theme.AppCompat.NoActionBar" } else { "@android:style/Theme.Material.Light.NoActionBar" },
        changes,
        // tabletas con targetSdk 36: sin esto se ignora la orientación que pide la ventana (deja de valer en la 37)
        if spkui { "            <property android:name=\"android.window.PROPERTY_COMPAT_ALLOW_RESTRICTED_RESIZABILITY\" android:value=\"true\" />\n" } else { "" },
        service));
    let pack = |code: &str| if code.trim_start().starts_with("package ") { code.to_string() } else { format!("package app.spork\n\n{}", code) };
    w("app/src/main/kotlin/app/spork/Program.kt", &pack(kt_code));
    w("app/src/main/kotlin/app/spork/SbRuntime.kt", &pack(runtime));
    w("app/src/main/kotlin/app/spork/SbDevice.kt", SB_DEVICE);
    w("app/src/main/kotlin/app/spork/MainActivity.kt", if ui_compose { ACTIVITY_COMPOSE } else if has_ui { ACTIVITY_WEB } else { AND_NOUI_ACTIVITY });
    if ui_compose { w("app/src/main/kotlin/app/spork/SbUi.kt", UI_COMPOSE); } else { let _ = std::fs::remove_file(dir.join("app/src/main/kotlin/app/spork/SbUi.kt")); }
    // piezas de spkui: el Kotlin de wry y la .so (se quitan si el programa ya no las usa)
    let jni = dir.join("app/src/main/jniLibs");
    let _ = std::fs::remove_dir_all(&jni);
    for (f, body) in WRY_KT {
        let rel = format!("app/src/main/kotlin/app/spork/{}", f);
        if spkui { w(&rel, body); } else { let _ = std::fs::remove_file(dir.join(&rel)); }
    }
    if let Some(l) = &libs {
        for a in &abis {
            let to = jni.join(a);
            let _ = std::fs::create_dir_all(&to);
            if let Err(e) = std::fs::copy(l.join(a).join("libspkui.so"), to.join("libspkui.so")) { eprintln!("No puedo copiar libspkui.so ({}): {}", a, e); exit(1) }
        }
    }
    let assets = src.with_file_name("assets");
    if assets.is_dir() { let t = dir.join("app/src/main/assets/assets"); let _ = std::fs::remove_dir_all(&t); copy_dir(&assets, &t); }
    // las páginas .htv/.htx que están junto al .sb van a la raíz de los assets del APK
    let root = dir.join("app/src/main/assets");
    let is_htv = |p: &std::path::Path| p.extension().map(|e| e.eq_ignore_ascii_case("htv") || e.eq_ignore_ascii_case("htx")).unwrap_or(false);
    if let Ok(rd) = std::fs::read_dir(&root) { for e in rd.flatten() { if is_htv(&e.path()) { let _ = std::fs::remove_file(e.path()); } } }
    let from = src.parent().filter(|d| !d.as_os_str().is_empty()).unwrap_or(std::path::Path::new("."));
    if let Ok(rd) = std::fs::read_dir(from) {
        for e in rd.flatten() {
            if spkui && is_htv(&e.path()) && e.path().is_file() { let _ = std::fs::create_dir_all(&root); let _ = std::fs::copy(e.path(), root.join(e.file_name())); }
        }
    }
    println!("Proyecto Android en {}", dir.display());

    // --- emulador ---
    let adb = tool_in(&sdk.join("platform-tools"), "adb");
    let adb_out = |args: &[&str]| -> String { std::process::Command::new(&adb).args(args).output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default() };
    let has_device = || adb_out(&["devices"]).lines().skip(1).any(|l| l.trim_end().ends_with("\tdevice"));
    let _ = std::process::Command::new(&adb).arg("start-server").stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status();
    if !has_device() {
        let emu = tool_in(&sdk.join("emulator"), "emulator");
        let avds = std::process::Command::new(&emu).arg("-list-avds").output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();
        let Some(avd) = avds.lines().map(|l| l.trim()).find(|l| !l.is_empty() && !l.starts_with("INFO")) else {
            eprintln!("No hay ningún dispositivo ni emulador (AVD). Crea uno en Android Studio → Device Manager y vuelve a ejecutar.");
            return;
        };
        println!("Arrancando el emulador «{}»…", avd);
        let _ = std::process::Command::new(&emu).args(["-avd", avd]).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn();
        let t0 = std::time::Instant::now();
        loop {
            if has_device() && adb_out(&["shell", "getprop", "sys.boot_completed"]).trim() == "1" { break; }
            if t0.elapsed().as_secs() > 240 { eprintln!("El emulador no ha terminado de arrancar en 4 minutos."); return; }
            std::thread::sleep(std::time::Duration::from_secs(2));
        }
    }

    // --- compilar, instalar y lanzar ---
    let Some(gradle) = find_gradle() else {
        eprintln!("No encuentro `gradle` (ni en el PATH ni en GRADLE_HOME). Abre {} en Android Studio y pulsa Run, o instala Gradle.", dir.display());
        return;
    };
    println!("Compilando con Gradle (la primera vez descarga dependencias y tarda)…");
    let st = std::process::Command::new(&gradle).arg("-p").arg(&dir).args([":app:installDebug", "--console=plain"]).env("ANDROID_HOME", &sdk).status();
    match st {
        Ok(s) if s.success() => {}
        _ => { eprintln!("Gradle ha fallado (mira el error arriba)."); exit(1) }
    }
    let _ = std::process::Command::new(&adb).args(["logcat", "-c"]).status();
    let comp = format!("{}/app.spork.MainActivity", app_id);
    // `-S` para y vuelve a lanzar la app: sin él, Android solo trae al frente la tarea anterior (pantalla en negro tras reinstalar)
    let _ = std::process::Command::new(&adb).args(["shell", "am", "force-stop", &app_id]).status();
    let _ = std::process::Command::new(&adb).args(["shell", "am", "start", "-S", "-n", &comp]).status();
    println!("App lanzada en el emulador. Salida del programa (Ctrl+C para dejar de verla):");
    let _ = std::process::Command::new(&adb).args(["logcat", "-v", "raw", "spork:I", "AndroidRuntime:E", "*:S"]).status();
}

/// Ventana para el Kotlin de escritorio: entrada = una línea por lote de JS (cadena JSON); salida = una línea por evento.
fn host_window(a: &[String]) {
    use std::io::{BufRead, Write};
    let title = a.get(0).cloned().unwrap_or_else(|| "spk".into());
    let w: u32 = a.get(1).and_then(|x| x.parse().ok()).filter(|n| *n > 0).unwrap_or(800);
    let h: u32 = a.get(2).and_then(|x| x.parse().ok()).filter(|n| *n > 0).unwrap_or(600);
    let base = std::env::var("SPK_ASSET_DIR").unwrap_or_else(|_| ".".into());
    interp::set_asset_base(&format!("{}/x", base.trim_end_matches(['/', '\\'])));
    let port = interp::start_frame_server();
    fn emit(l: String) { let mut o = std::io::stdout().lock(); let _ = writeln!(o, "{}", l); let _ = o.flush(); }
    emit(format!("port\t{}", port));
    let s = |v: &serde_json::Value| v.as_str().map(|x| x.to_string()).unwrap_or_else(|| v.to_string());
    crate::gui::command("hk", move |a| { emit(format!("key\t{}\t{}", s(&a["k"]), a["d"].as_i64().unwrap_or(0))); Ok(crate::gui::json!({})) });
    crate::gui::command("hm", |a| { emit(format!("mouse\t{}\t{}", a["x"].as_f64().unwrap_or(0.0), a["y"].as_f64().unwrap_or(0.0))); Ok(crate::gui::json!({})) });
    crate::gui::command("hi", |a| { emit(format!("input\t{}\t{}", a["id"].as_i64().unwrap_or(0), a["t"].to_string())); Ok(crate::gui::json!({})) });
    crate::gui::command("hc", |a| { emit(format!("click\t{}", a["id"].as_i64().unwrap_or(0))); Ok(crate::gui::json!({})) });
    crate::gui::command("hr", |_| { emit("ready".into()); Ok(crate::gui::json!({})) });
    // JS que llega por la entrada estándar
    std::thread::spawn(|| {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            if let Ok(js) = serde_json::from_str::<String>(&line) { let _ = crate::gui::eval(&js); }
        }
        exit(0);   // el programa Kotlin terminó
    });
    let shim = "<script>window.SporkBridge={key:function(k,d){__spkui.invoke('hk',{k:k,d:d})},mouse:function(x,y){__spkui.invoke('hm',{x:x,y:y})},input:function(i,t){__spkui.invoke('hi',{id:i,t:t})},click:function(i){__spkui.invoke('hc',{id:i})},ready:function(){__spkui.invoke('hr',{})}};</script>";
    let html = emit_ts::ui_page().replacen("<head>", &format!("<head>{}", shim), 1);
    let opts = crate::gui::Options { title, width: w, height: h, devtools: std::env::var_os("SPK_DEVTOOLS").is_some(), icon: crate::gui::app_icon(interp::asset_base()), ..Default::default() };
    if let Err(e) = crate::gui::run_html(&html, &opts) { eprintln!("Error abriendo la ventana: {}", e); exit(1); }
    exit(0);
}

/// Busca `kotlinc`: variable KOTLINC, el PATH, KOTLIN_HOME y los sitios habituales (el de Android Studio / IntelliJ incluido).
/// Un programa lanzado desde un editor puede tener un PATH antiguo (heredado de cuando se abrió), así que no basta con el PATH.
fn find_kotlinc() -> String {
    let exe = if cfg!(windows) { "kotlinc.bat" } else { "kotlinc" };
    if let Ok(k) = std::env::var("KOTLINC") { if !k.trim().is_empty() { return k; } }
    if std::process::Command::new(exe).arg("-version").stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status().is_ok() { return exe.to_string(); }
    let mut dirs: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(h) = std::env::var("KOTLIN_HOME") { let h = h.trim().trim_matches('"').to_string(); dirs.push(std::path::Path::new(&h).join("bin")); dirs.push(std::path::PathBuf::from(&h)); }
    for var in ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA", "USERPROFILE"] {
        if let Ok(b) = std::env::var(var) {
            let b = std::path::PathBuf::from(b);
            dirs.push(b.join("Android/Android Studio/plugins/Kotlin/kotlinc/bin"));
            dirs.push(b.join("kotlinc/bin"));
            dirs.push(b.join("scoop/apps/kotlin/current/bin"));
            if let Ok(rd) = std::fs::read_dir(b.join("JetBrains")) {
                for e in rd.flatten() { dirs.push(e.path().join("plugins/Kotlin/kotlinc/bin")); }
            }
        }
    }
    dirs.push("/usr/local/bin".into()); dirs.push("/opt/kotlinc/bin".into());
    if let Ok(h) = std::env::var("HOME") { dirs.push(std::path::Path::new(&h).join(".sdkman/candidates/kotlin/current/bin")); }
    for d in dirs { let f = d.join(exe); if f.is_file() { return f.to_string_lossy().to_string(); } }
    exe.to_string()
}

#[allow(unreachable_code, unused_variables)]
fn main() {
    // `--devtools` (en cualquier posición): abre la ventana con las herramientas de desarrollo (F12 / clic derecho → Inspeccionar).
    // Se quita de los argumentos del programa y se pasa por entorno, así llega también a los .exe generados.
    // También vale `-devtools` o `devtools` como último argumento (p. ej. `spk %f devtools` desde un editor).
    let all: Vec<String> = std::env::args().skip(1).collect();
    let is_dt = |i: usize, a: &String| a == "--devtools" || a == "-devtools" || (a == "devtools" && i > 0 && i + 1 == all.len());
    let devtools = all.iter().enumerate().any(|(i, a)| is_dt(i, a));
    if devtools { std::env::set_var("SPK_DEVTOOLS", "1"); }
    let args: Vec<String> = all.iter().enumerate().filter(|(i, a)| !is_dt(*i, a)).map(|(_, a)| a.clone()).collect();

    // `spk __window <título> <ancho> <alto>`: ventana (spkui) para programas Kotlin/JVM, controlada por tuberías (ver kt/ui_desktop.kt)
    if args.first().map(|s| s.as_str()) == Some("__window") { host_window(&args[1..]); return; }

    // `spk pack` / `spk unpack`: .wsk y .exe autónomos (compatibles con Spork)
    #[cfg(not(target_arch = "wasm32"))]
    if matches!(args.first().map(|s| s.as_str()), Some("pack") | Some("unpack")) { pack_cli(&args); return; }
    // `spk serve`: servidor web local para una página, una carpeta o un .sb (ver web_opts.rs)
    #[cfg(not(target_arch = "wasm32"))]
    if args.first().map(|s| s.as_str()) == Some("serve") { serve_cli(&args); return; }
    // este .exe lleva una app pegada al final (spk pack --exe): se abre sin más
    #[cfg(not(target_arch = "wasm32"))]
    let packed: Option<String> = wsk::read_self_pack().and_then(|z| wsk::extract(&z, None).ok()).and_then(|d| wsk::entry(&d).or_else(|| wsk::sb_entry(&d))).map(|p| p.to_string_lossy().to_string());
    #[cfg(target_arch = "wasm32")]
    let packed: Option<String> = None;
    let args: Vec<String> = match &packed { Some(e) => { let mut a = vec![e.clone()]; a.extend(args); a } _ => args };

    // `spk --version` (un .exe con app pegada pasa sus argumentos a la app)
    if packed.is_none() && matches!(args.first().map(|s| s.as_str()), Some("--version") | Some("-V")) {
        println!("spk {}", env!("CARGO_PKG_VERSION"));
        return;
    }

    // spk [run|check|interp] archivo.sb [argumentos del programa...]
    // `ispk` = `spk ispk [archivo.sb]` (o `spk` sin nada): modo interactivo
    let ispk = !cfg!(target_arch = "wasm32") && (args.is_empty() || args[0] == "ispk");
    let ispk_file = if ispk { args.get(1).cloned() } else { None };
    let (cmd, file, rest) = match args.as_slice() {
        _ if ispk => ("ispk".to_string(), String::new(), vec![]),
        [] => {
            eprintln!("Uso: spk [run|check|interp] archivo.sb [argumentos...]");
            exit(2)
        }
        [c, f, rest @ ..] if matches!(c.as_str(), "run" | "check" | "interp" | "rs" | "kt" | "ktn" | "cs" | "ts" | "js" | "html") => (c.clone(), f.clone(), rest.to_vec()),
        [f, rest @ ..] => ("run".to_string(), f.clone(), rest.to_vec()),
    };
    // .wsk sin página (solo un `.sb` + `assets/`): se extrae y se ejecuta el programa como `spk run programa.sb`
    #[cfg(not(target_arch = "wasm32"))]
    let (cmd, file) = if file.to_lowercase().ends_with(".wsk") {
        match std::fs::read(&file).map_err(|e| format!("no puedo leer {}: {}", file, e)).and_then(|z| wsk::extract(&z, None)) {
            Ok(d) if wsk::entry(&d).is_none() => match wsk::sb_entry(&d) {
                Some(sb) => { let _ = std::env::set_current_dir(&d); ("run".to_string(), sb.to_string_lossy().to_string()) }
                None => (cmd, file),
            },
            _ => (cmd, file),
        }
    } else { (cmd, file) };
    native::set_args(rest);

    let (tx, rx) = mpsc::channel::<interp::WinReq>();
    interp::init_win(tx.clone());

    // WebAssembly: sin hilos; se ejecuta directamente (la pila grande se pide al enlazador, ver .cargo/config.toml)
    #[cfg(target_arch = "wasm32")]
    { execute(&cmd, &file); exit(0); }

    // .htv / .htx / .html: páginas HTML de spkui; se abren directamente en una ventana
    let lf = file.to_lowercase();
    let is_page = [".htv", ".htx", ".html", ".htm", ".spk", ".wsk"].iter().any(|e| lf.ends_with(e));
    // `spk foto.jpg`, `spk cancion.mp3`, `spk video.mp4`: se abren en una ventana
    let is_media = media::es_medio(&file);
    let h = if is_media {
        let p = std::path::PathBuf::from(&file);
        if !p.is_file() { eprintln!("No existe '{}'", file); exit(1) }
        let title = p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        let safe: String = title.chars().filter(|c| !matches!(c, '\'' | '"' | '\\' | '<' | '>' | '\n' | '\r')).collect();
        let script = format!("<script>__media({},'{}',0,0,0,0)</script></body>", media::registrar(p), safe);
        let html = interp::WINDOW_HTML.replacen("</body>", &script, 1);
        let _ = tx.send(interp::WinReq { title, w: 1000, h: 700, html: Some(html) });
        std::thread::spawn(|| {})
    } else if is_page {
        let raw = lf.ends_with(".html") || lf.ends_with(".htm");
        let res: Result<String, String> = if lf.ends_with(".wsk") {
            std::fs::read(&file).map_err(|e| format!("no puedo leer {}: {}", file, e))
                .and_then(|z| wsk::extract(&z, None))
                .and_then(|d| wsk::entry(&d).ok_or_else(|| "el .wsk no trae app.htv ni un .sb".to_string()))
                .and_then(|e| { let e = e.to_string_lossy().to_string(); interp::set_asset_base(&e); open_page(&e) })
        } else if lf.ends_with(".spk") {
            // Spork antiguo: se ejecuta con sporkw.js dentro de la ventana
            interp::set_asset_base(&file);
            std::fs::read_to_string(&file).map_err(|e| format!("no puedo leer {}: {}", file, e)).map(|src| {
                let name = std::path::Path::new(&file).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                interp::inject_helper(wsk::spk_page(&name, &src))
            })
        } else {
            interp::set_asset_base(&file);
            if raw { interp::web_page_raw(&file) } else { open_page(&file) }
        };
        match res {
            Ok(html) => {
                let title = html_title(&html).unwrap_or_else(|| {
                    std::path::Path::new(&file).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default()
                });
                // cabecera del .htv (title / width / height)
                let (mut title, mut ww, mut hh) = (title, 1100i64, 720i64);
                if lf.ends_with(".htv") {
                    if let Ok(src) = std::fs::read_to_string(&file) {
                        for (k, v) in interp::htv_split(&src).0 {
                            match k.as_str() { "title" => title = v, "width" => ww = v.parse().unwrap_or(ww), "height" => hh = v.parse().unwrap_or(hh), _ => {} }
                        }
                    }
                }
                let _ = tx.send(interp::WinReq { title, w: ww, h: hh, html: Some(html) });
            }
            Err(e) => { eprintln!("{}", e); exit(1) }
        }
        std::thread::spawn(|| {})
    } else {
        std::thread::Builder::new()
            .stack_size(256 * 1024 * 1024)
            .spawn(move || if cmd == "ispk" {
                #[cfg(not(target_arch = "wasm32"))]
                { interp::repl::run(ispk_file); exit(0); }
            } else { execute(&cmd, &file) })
            .unwrap()
    };

    crate::gui::command("key", |a| {
        interp::on_key(a);
        Ok(crate::gui::json!({}))
    });

    crate::gui::command("mouse", |a| {
        interp::on_mouse(a);
        Ok(crate::gui::json!({}))
    });

    // Ficheros para páginas sporkw (.spk/.htx): solo dentro de `assets/` del
    // programa; las rutas relativas cuelgan de esa carpeta.
    crate::gui::command("fs", |a| {
        let op = a["op"].as_str().unwrap_or("");
        let p = a["p"].as_str().unwrap_or("");
        let d = a["d"].as_str().unwrap_or("");
        let full = match fs_resolve(p) { Ok(f) => f, Err(e) => return Ok(crate::gui::json!({"err": e})) };
        use std::io::Write;
        let r: Result<serde_json::Value, String> = match op {
            "read" => std::fs::read_to_string(&full).map(|t| crate::gui::json!({"v": t}))
                .map_err(|_| format!("f_read: no existe {}", p)),
            "write" => { if let Some(dir) = full.parent() { let _ = std::fs::create_dir_all(dir); }
                std::fs::write(&full, d).map(|_| crate::gui::json!({"v": null})).map_err(|e| e.to_string()) }
            "append" => { if let Some(dir) = full.parent() { let _ = std::fs::create_dir_all(dir); }
                std::fs::OpenOptions::new().create(true).append(true).open(&full)
                    .and_then(|mut fh| fh.write_all(d.as_bytes())).map(|_| crate::gui::json!({"v": null})).map_err(|e| e.to_string()) }
            "exists" => Ok(crate::gui::json!({"v": full.exists()})),
            "delete" => std::fs::remove_file(&full).map(|_| crate::gui::json!({"v": null})).map_err(|e| e.to_string()),
            _ => Err("operación desconocida".into()),
        };
        Ok(match r { Ok(v) => v, Err(e) => crate::gui::json!({"err": e}) })
    });

    // SQLite para las páginas (#@htv, #@htx, #@html en ventana): el módulo `sql` de la página llama aquí (ver sql.rs)
    crate::gui::command("sql", |a| Ok(sql::page_cmd(a)));

    // Resto de funciones de sistema que sporkw no puede hacer en el navegador.
    crate::gui::command("sys", |a| {
        let op = a["op"].as_str().unwrap_or("").to_string();
        let args: Vec<serde_json::Value> = serde_json::from_str(a["a"].as_str().unwrap_or("[]")).unwrap_or_default();
        Ok(match sys_op(&op, &args) { Ok(v) => crate::gui::json!({"v": v}), Err(e) => crate::gui::json!({"err": e}) })
    });

    crate::gui::command("web_msg", |a| {
        interp::on_web_msg(a);
        Ok(crate::gui::json!({}))
    });

    crate::gui::command("ui_ready", |_| {
        interp::on_ui_ready();
        Ok(crate::gui::json!({}))
    });

    crate::gui::command("ui_click", |a| {
        interp::on_ui_click(a);
        Ok(crate::gui::json!({}))
    });

    crate::gui::command("ui_input", |a| {
        interp::on_ui_input(a);
        Ok(crate::gui::json!({}))
    });

    loop {
        match rx.try_recv() {
            Ok(req) => {
                let opts = crate::gui::Options {
                    title: req.title.clone(),
                    width: req.w as u32,
                    height: req.h as u32,
                    devtools: std::env::var_os("SPK_DEVTOOLS").is_some(),
                    // páginas .html/.htv/.htx: los assets (imágenes, sonidos) se sirven desde la carpeta de la página
                    base_dir: if is_page {
                        interp::asset_base().map(|d| {
                            let p = std::path::PathBuf::from(if d.is_empty() { ".".to_string() } else { d });
                            std::fs::canonicalize(&p).map(|c| std::path::PathBuf::from(c.to_string_lossy().trim_start_matches(r"\\?\").to_string())).unwrap_or(p)
                        })
                    } else { None },
                    icon: crate::gui::app_icon(interp::asset_base()),
                    ..Default::default()
                };

                let fport = interp::start_frame_server();
                let window = if std::env::var_os("SPK_VENTANA_ANTIGUA").is_some() { interp::WINDOW_HTML_OLD } else { interp::WINDOW_HTML };
                let html = req.html.as_deref().unwrap_or(window)
                    .replace("__FRAME_PORT__", &fport.to_string())
                    .replace("__WIN_W__", &req.w.max(0).to_string()).replace("__WIN_H__", &req.h.max(0).to_string());

                let result = crate::gui::run_html(&html, &opts);
                if let Err(e) = &result { eprintln!("Error abriendo la ventana: {}", e); }
                // en `ispk` cerrar la ventana no sale: se abrirá otra cuando haga falta
                if ispk {
                    while rx.try_recv().is_ok() {}
                    interp::window_closed();
                    continue;
                }
                exit(if result.is_ok() { 0 } else { 1 });
            }
            Err(mpsc::TryRecvError::Empty) => {
                if h.is_finished() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(mpsc::TryRecvError::Disconnected) => break,
        }
    }

    let _ = h.join();
}

/// escribe `assets/` junto a la página (el programa compilado a un `.js` y el CSS) y deja la página apuntando a él
fn write_web_assets(page_path: &std::path::Path, page: &str) {
    let fail = |p: &std::path::Path, e: std::io::Error| -> ! { eprintln!("No puedo escribir {}: {}", p.display(), e); exit(1) };
    let dir = page_path.parent().map(|p| p.to_path_buf()).unwrap_or_default().join("assets");
    let _ = std::fs::create_dir_all(&dir);
    let stem = page_path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let taken = |n: &str| std::fs::read(dir.join("js").join(n)).map(|b| !emit_ts::is_generated_js(&String::from_utf8_lossy(&b))).unwrap_or(false);
    let (new_page, files) = emit_ts::web_assets(page, &stem, &taken);
    for (n, c) in files {
        let f = dir.join(&n);
        if let Some(d) = f.parent() { let _ = std::fs::create_dir_all(d); }
        if let Err(e) = std::fs::write(&f, c) { fail(&f, e); }
    }
    if new_page != page { if let Err(e) = std::fs::write(page_path, new_page) { fail(page_path, e); } }
}

/// `spk pack entrada [-o salida.wsk|salida.exe] [--exe]` · `spk unpack app.wsk [carpeta]`
#[cfg(not(target_arch = "wasm32"))]
fn pack_cli(args: &[String]) {
    use std::path::{Path, PathBuf};
    let fail = |m: String| -> ! { eprintln!("{}", m); exit(1) };
    if args[0] == "unpack" {
        let Some(f) = args.get(1) else { fail("Uso: spk unpack app.wsk [carpeta]".into()) };
        let z = std::fs::read(f).unwrap_or_else(|e| fail(format!("no puedo leer {}: {}", f, e)));
        let dir = args.get(2).map(PathBuf::from).unwrap_or_else(|| Path::new(f).with_extension(""));
        wsk::extract(&z, Some(&dir)).unwrap_or_else(|e| fail(e));
        println!("Extraído en {}", dir.display());
        return;
    }
    let mut input: Option<String> = None; let mut out: Option<String> = None; let mut exe = false;
    let mut i = 1;
    while i < args.len() {
        let a = &args[i];
        if a == "--exe" { exe = true; }
        else if a == "-o" || a == "--out" { i += 1; out = args.get(i).cloned(); }
        else if let Some(o) = a.strip_prefix("--out=").or_else(|| a.strip_prefix("-o=")) { out = Some(o.to_string()); }
        else if input.is_none() { input = Some(a.clone()); }
        i += 1;
    }
    let Some(input) = input else { fail("Uso: spk pack app.{sb,spk,html,wsk} [-o salida.wsk|salida.exe] [--exe]".into()) };
    if out.as_deref().map(|o| o.to_lowercase().ends_with(".exe")).unwrap_or(false) { exe = true; }
    let ip = Path::new(&input);
    let dir = ip.parent().map(|p| if p.as_os_str().is_empty() { PathBuf::from(".") } else { p.to_path_buf() }).unwrap_or_else(|| PathBuf::from("."));
    let name = ip.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let ext = ip.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    let zip: Vec<u8> = match ext.as_str() {
        "wsk" => { if !exe { fail("Un .wsk ya está empaquetado. Para un ejecutable: spk pack app.wsk -o app.exe".into()); } std::fs::read(&input).unwrap_or_else(|e| fail(format!("no puedo leer {}: {}", input, e))) }
        "html" | "htm" | "htv" => {
            let page = std::fs::read_to_string(&input).unwrap_or_else(|e| fail(format!("no puedo leer {}: {}", input, e)));
            wsk::build_zip(&page, &[dir.clone()], &[name.clone()]).unwrap_or_else(|e| fail(e))
        }
        "spk" => {
            let src = std::fs::read_to_string(&input).unwrap_or_else(|e| fail(format!("no puedo leer {}: {}", input, e)));
            wsk::build_zip(&wsk::spk_page(&name, &src), &[dir.clone()], &[]).unwrap_or_else(|e| fail(e))
        }
        "sb" => {
            let code = std::fs::read_to_string(&input).unwrap_or_else(|e| fail(format!("no puedo leer {}: {}", input, e)));
            let first = code.lines().next().unwrap_or("");
            // sin `#@html`/`#@htv`/`#@htx`: programa normal de spk; se empaqueta el .sb tal cual con sus assets
            if !["#@html", "#@htv", "#@htx"].iter().any(|d| first.trim_start().starts_with(d)) {
                let z = wsk::build_zip_sb(&name, code.as_bytes(), &[dir.clone()]).unwrap_or_else(|e| fail(e));
                let outp = out.map(PathBuf::from).unwrap_or_else(|| ip.with_extension(if exe { "exe" } else { "wsk" }));
                if exe { wsk::write_exe(&z, &outp).unwrap_or_else(|e| fail(e)); println!("EXE creado: {} ({:.1} MB)", outp.display(), std::fs::metadata(&outp).map(|m| m.len()).unwrap_or(0) as f64 / 1_048_576.0); }
                else { std::fs::write(&outp, &z).unwrap_or_else(|e| fail(format!("{}: {}", outp.display(), e))); println!("WSK creado: {} ({:.1} KB)", outp.display(), z.len() as f64 / 1024.0); }
                return;
            }
            let prog = compile(&input);
            let title = ip.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            let inline = first.split_whitespace().any(|w| w == "inline");
            let kind = if inline { emit_ts::Out::Html } else { emit_ts::Out::HtmlAssets };
            let page = emit_ts::emit_opts(&prog, kind, &title, first.split_whitespace().any(|w| w == "min")).unwrap_or_else(|e| fail(format!("Error al generar html:\n{}", e)));
            let tmp = std::env::temp_dir().join(format!("spk-pack-{}", std::process::id()));
            let _ = std::fs::create_dir_all(&tmp);
            let mut page = page;
            if !inline {
                // el .js toma el nombre del programa; la página reescrita no se deja suelta en el paquete
                let tp = tmp.join(format!("{}.html", title));
                write_web_assets(&tp, &page);
                if let Ok(p) = std::fs::read_to_string(&tp) { page = p; }
                let _ = std::fs::remove_file(&tp);
            }
            let z = wsk::build_zip(&page, &[tmp.clone(), dir.clone()], &[]).unwrap_or_else(|e| fail(e));
            let _ = std::fs::remove_dir_all(&tmp);
            z
        }
        _ => fail(format!("spk pack: no sé empaquetar .{} (vale .sb con #@html/#@htv/#@htx, .spk, .html, .htv y .wsk)", ext)),
    };
    let outp = out.map(PathBuf::from).unwrap_or_else(|| ip.with_extension(if exe { "exe" } else { "wsk" }));
    if exe { wsk::write_exe(&zip, &outp).unwrap_or_else(|e| fail(e)); println!("EXE creado: {} ({:.1} MB)", outp.display(), std::fs::metadata(&outp).map(|m| m.len()).unwrap_or(0) as f64 / 1_048_576.0); }
    else { std::fs::write(&outp, &zip).unwrap_or_else(|e| fail(format!("{}: {}", outp.display(), e))); println!("WSK creado: {} ({:.1} KB)", outp.display(), zip.len() as f64 / 1024.0); }
}

/// `.htv` / `.htx`: página HTML de spkui. Un `.htx` que no es HTML sino código Spork (las apps de consola del Spork antiguo)
/// se ejecuta con sporkw.js dentro de la ventana, igual que un `.spk`; así no hace falta spork.exe.
fn open_page(path: &str) -> Result<String, String> {
    #[cfg(not(target_arch = "wasm32"))]
    if path.to_lowercase().ends_with(".htx") {
        if let Ok(src) = std::fs::read_to_string(path) {
            if !src.trim_start().starts_with('<') {
                let name = std::path::Path::new(path).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                return Ok(interp::inject_helper(wsk::spk_page(&name, &src)));
            }
        }
    }
    interp::web_page(path)
}


/// Resuelve una ruta de una página sporkw dentro de `<carpeta del programa>/assets`.
fn fs_resolve(p: &str) -> Result<std::path::PathBuf, String> {
    let base = std::path::PathBuf::from(interp::asset_base().unwrap_or_else(|| ".".into())).join("assets");
    let given = std::path::Path::new(p);
    let start = if given.is_absolute() { given.to_path_buf() } else { base.join(given) };
    let mut full = std::path::PathBuf::new();
    for c in start.components() {
        match c {
            std::path::Component::ParentDir => { full.pop(); }
            std::path::Component::CurDir => {}
            o => full.push(o.as_os_str()),
        }
    }
    let norm = |x: &std::path::Path| x.to_string_lossy().replace("\\?\\", "").to_lowercase().replace('\\', "/");
    if !norm(&full).starts_with(&norm(&base)) {
        return Err(format!("acceso denegado (solo se permite la carpeta assets): {}", p));
    }
    Ok(full)
}

fn wild(pat: &[char], s: &[char]) -> bool {
    match pat.first() {
        None => s.is_empty(),
        Some('*') => (0..=s.len()).any(|i| wild(&pat[1..], &s[i..])),
        Some('?') => !s.is_empty() && wild(&pat[1..], &s[1..]),
        Some(c) => s.first().map_or(false, |x| x.eq_ignore_ascii_case(c)) && wild(&pat[1..], &s[1..]),
    }
}

fn sys_op(op: &str, a: &[serde_json::Value]) -> Result<serde_json::Value, String> {
    use serde_json::{json, Value};
    let st = |i: usize| a.get(i).map(|v| v.as_str().map(|s| s.to_string()).unwrap_or_else(|| v.to_string())).unwrap_or_default();
    let list = |d: &std::path::Path, dirs: Option<bool>| -> Result<Value, String> {
        let mut v: Vec<String> = std::fs::read_dir(d).map_err(|e| e.to_string())?.filter_map(|e| e.ok())
            .filter(|e| dirs.map_or(true, |w| e.path().is_dir() == w)).map(|e| e.file_name().to_string_lossy().to_string()).collect();
        v.sort(); Ok(json!(v))
    };
    match op {
        "ls" | "dir" => list(&fs_resolve(&if a.is_empty() { ".".into() } else { st(0) })?, None),
        "dir_list" => list(&fs_resolve(&st(0))?, Some(true)),
        "dir_list_files" => list(&fs_resolve(&st(0))?, Some(false)),
        "mkdir" => std::fs::create_dir_all(fs_resolve(&st(0))?).map(|_| Value::Null).map_err(|e| e.to_string()),
        "deltree" => { let p = fs_resolve(&st(0))?; if p.exists() { std::fs::remove_dir_all(p).map_err(|e| e.to_string())?; } Ok(Value::Null) }
        "dir_exists_q" => Ok(json!(fs_resolve(&st(0))?.is_dir())),
        "dir_move_q" => Ok(json!(std::fs::rename(fs_resolve(&st(0))?, fs_resolve(&st(1))?).is_ok())),
        "f_copy" => std::fs::copy(fs_resolve(&st(0))?, fs_resolve(&st(1))?).map(|_| Value::Null).map_err(|e| e.to_string()),
        "f_move" => std::fs::rename(fs_resolve(&st(0))?, fs_resolve(&st(1))?).map(|_| Value::Null).map_err(|e| e.to_string()),
        "f_rename" => { let p = fs_resolve(&st(0))?; let n = p.with_file_name(st(1)); std::fs::rename(&p, n).map(|_| Value::Null).map_err(|e| e.to_string()) }
        "f_glob" => {
            let pat = st(0).replace('\\', "/");
            let (dir, fp) = match pat.rfind('/') { Some(i) => (pat[..i].to_string(), pat[i + 1..].to_string()), None => (".".into(), pat.clone()) };
            let d = fs_resolve(&dir)?;
            let pc: Vec<char> = fp.chars().collect();
            let mut v: Vec<String> = std::fs::read_dir(&d).map_err(|e| e.to_string())?.filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().to_string())
                .filter(|n| wild(&pc, &n.chars().collect::<Vec<_>>()))
                .map(|n| if dir == "." { n } else { format!("{}/{}", dir, n) }).collect();
            v.sort(); Ok(json!(v))
        }
        "temp_file" => {
            let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
            let (pre, suf) = (st(0), st(1));
            let name = format!("tmp/{}{:x}{}", pre, n, suf);
            std::fs::create_dir_all(fs_resolve("tmp")?).map_err(|e| e.to_string())?;
            Ok(json!(name))
        }
        "read_bytes" => std::fs::read(fs_resolve(&st(0))?).map(|b| json!(b)).map_err(|e| e.to_string()),
        "write_bytes" => {
            let b: Vec<u8> = a.get(1).and_then(|v| v.as_array()).map(|x| x.iter().map(|n| n.as_u64().unwrap_or(0) as u8).collect()).unwrap_or_default();
            let p = fs_resolve(&st(0))?; if let Some(d) = p.parent() { let _ = std::fs::create_dir_all(d); }
            std::fs::write(p, b).map(|_| Value::Null).map_err(|e| e.to_string())
        }
        #[cfg(not(target_arch = "wasm32"))]
        "zip_create" => {
            use std::io::Write;
            let out = fs_resolve(&st(0))?; let src = fs_resolve(&st(1))?;
            let f = std::fs::File::create(&out).map_err(|e| e.to_string())?;
            let mut z = zip::ZipWriter::new(f);
            let opt = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
            fn walk(z: &mut zip::ZipWriter<std::fs::File>, root: &std::path::Path, cur: &std::path::Path, opt: zip::write::SimpleFileOptions) -> Result<(), String> {
                use std::io::Write;
                if cur.is_dir() {
                    for e in std::fs::read_dir(cur).map_err(|e| e.to_string())?.flatten() { walk(z, root, &e.path(), opt)?; }
                } else {
                    let rel = cur.strip_prefix(root.parent().unwrap_or(root)).unwrap_or(cur).to_string_lossy().replace('\\', "/");
                    z.start_file(rel, opt).map_err(|e| e.to_string())?;
                    z.write_all(&std::fs::read(cur).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
                }
                Ok(())
            }
            walk(&mut z, &src, &src, opt)?; z.finish().map_err(|e| e.to_string())?; let _ = Write::flush(&mut std::io::sink());
            Ok(Value::Null)
        }
        #[cfg(not(target_arch = "wasm32"))]
        "zip_extract" => {
            let zp = fs_resolve(&st(0))?; let dst = fs_resolve(&st(1))?;
            let mut z = zip::ZipArchive::new(std::fs::File::open(zp).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
            for i in 0..z.len() {
                let mut f = z.by_index(i).map_err(|e| e.to_string())?;
                let Some(rel) = f.enclosed_name() else { continue };
                let o = dst.join(rel);
                if f.is_dir() { let _ = std::fs::create_dir_all(&o); continue; }
                if let Some(d) = o.parent() { let _ = std::fs::create_dir_all(d); }
                let mut w = std::fs::File::create(&o).map_err(|e| e.to_string())?;
                std::io::copy(&mut f, &mut w).map_err(|e| e.to_string())?;
            }
            Ok(Value::Null)
        }
        #[cfg(not(target_arch = "wasm32"))]
        "zip_list" => {
            let z = zip::ZipArchive::new(std::fs::File::open(fs_resolve(&st(0))?).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
            Ok(json!(z.file_names().map(|s| s.to_string()).collect::<Vec<_>>()))
        }
        "run" | "run_args" => {
            let mut cmd = if op == "run_args" || a.len() > 1 && a[1].is_array() {
                let mut c = std::process::Command::new(st(0));
                if let Some(arr) = a.get(1).and_then(|v| v.as_array()) { for x in arr { c.arg(x.as_str().map(|s| s.to_string()).unwrap_or_else(|| x.to_string())); } }
                c
            } else if cfg!(windows) { let mut c = std::process::Command::new("cmd"); c.args(["/c", &st(0)]); c } else { let mut c = std::process::Command::new("sh"); c.args(["-c", &st(0)]); c };
            if let Some(b) = interp::asset_base() { cmd.current_dir(b); }
            let o = cmd.output().map_err(|e| e.to_string())?;
            Ok(json!(String::from_utf8_lossy(&o.stdout).trim().to_string()))
        }
        "which" => {
            let n = st(0);
            let exts: Vec<String> = if cfg!(windows) { std::iter::once(String::new()).chain(std::env::var("PATHEXT").unwrap_or(".EXE;.CMD;.BAT;.COM".into()).split(';').map(|s| s.to_lowercase())).collect() } else { vec![String::new()] };
            for d in std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()) {
                for e in &exts { let p = d.join(format!("{}{}", n, e)); if p.is_file() { return Ok(json!(p.to_string_lossy())); } }
            }
            Ok(json!(""))
        }
        "cd" => Ok(Value::Null),
        "dns_resolve" => {
            use std::net::ToSocketAddrs;
            let h = st(0);
            Ok(json!((h.as_str(), 0).to_socket_addrs().map_err(|e| e.to_string())?.map(|a| a.ip().to_string()).collect::<Vec<_>>()))
        }
        "port_open_q" => {
            use std::net::ToSocketAddrs;
            let port = a.get(1).and_then(|v| v.as_u64()).unwrap_or(0) as u16;
            let ok = (st(0).as_str(), port).to_socket_addrs().ok().and_then(|mut it| it.next())
                .map_or(false, |ad| std::net::TcpStream::connect_timeout(&ad, std::time::Duration::from_millis(1000)).is_ok());
            Ok(json!(ok))
        }
        "ping_q" => {
            let mut c = std::process::Command::new("ping");
            if cfg!(windows) { c.args(["-n", "1", "-w", "1000"]); } else { c.args(["-c", "1", "-W", "1"]); }
            Ok(json!(c.arg(st(0)).output().map(|o| o.status.success()).unwrap_or(false)))
        }
        _ => Err(format!("{}(): no soportado", op)),
    }
}

fn file_dir_of(file: &str) -> std::path::PathBuf {
    let d = std::path::Path::new(file).parent().map(|p| p.to_path_buf()).unwrap_or_default();
    if d.as_os_str().is_empty() { ".".into() } else { d }
}

/// mimalloc reserva y libera cadenas pequeñas bastante más rápido que el asignador del sistema.
#[cfg(not(target_arch = "wasm32"))]
#[global_allocator]
static MEMORIA: mimalloc::MiMalloc = mimalloc::MiMalloc;

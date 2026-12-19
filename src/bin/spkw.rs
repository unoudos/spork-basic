// spkw: igual que `spk`, pero sin ventana de consola (subsistema GUI de Windows).
// Es un lanzador mínimo: ejecuta el `spk` que hay junto a él, sin consola y con los mismos argumentos,
// y devuelve su código de salida. Para apps con ventana (spkui / .htv / .htx) y asociaciones de archivo.
#![cfg_attr(windows, windows_subsystem = "windows")]

use std::process::{Command, Stdio};

fn main() {
    let exe = std::env::current_exe().ok();
    let name = if cfg!(windows) { "spk.exe" } else { "spk" };
    // `spk` junto a `spkw`; si no está, se busca en el PATH
    let spk = exe
        .and_then(|p| p.parent().map(|d| d.join(name)))
        .filter(|p| p.exists())
        .unwrap_or_else(|| name.into());

    let mut cmd = Command::new(spk);
    cmd.args(std::env::args_os().skip(1))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }

    match cmd.status() {
        Ok(s) => std::process::exit(s.code().unwrap_or(1)),
        Err(_) => std::process::exit(127),
    }
}

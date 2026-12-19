//! Modo interactivo (`spk ispk`). Cada entrada se comprueba junto con las declaraciones anteriores,
//! pero solo se ejecutan sus sentencias: las variables conservan su valor y nada se repite.
//! Lo que se dibuje o los controles que se creen salen en una ventana que se abre sola.

use super::*;
use crate::ast::{Program, Stmt};
use std::collections::{HashMap, HashSet};
use std::io::{BufWriter, Write};
use std::rc::Rc;

const AYUDA: &str = "\
Escribe código y pulsa Intro. Una expresión suelta muestra su valor.
Si quedan llaves, paréntesis o corchetes abiertos, sigue en la línea siguiente.
Redefinir una función la sustituye.
  .vars          variables y su valor
  .funcs         funciones y structs definidos
  .abrir ruta    abre una foto, canción o vídeo (vale arrastrar el archivo)
  .load f.sb     carga y ejecuta un archivo (llama tú a main() si la tiene)
  .cerrar        cierra la ventana (se vuelve a abrir al dibujar)
  .reset         empieza de cero y cierra la ventana
  .ayuda         esta ayuda
  .salir         salir (también `exit` o Ctrl+Z e Intro en Windows)

Para dibujar: ui.circle(100, 100, 40, \"red\")   Controles: var b = ui.button(20, 20, 120, 36, \"Hola\")";

/// Un trozo de nivel superior que hay que recordar porque declara algo.
#[derive(Clone)]
struct Chunk { id: usize, src: String, funcs: Vec<String>, structs: Vec<String>, lambdas: usize }

struct Parsed { funcs: Vec<String>, structs: Vec<String>, stmts: usize, lambdas: usize, declares: bool }

#[derive(Default)]
struct Session {
    chunks: Vec<Chunk>,
    next_id: usize,
    /// valores de las variables del nivel superior
    vars: HashMap<String, Value>,
    order: Vec<String>,
    /// claves estables de las funciones y structs a los que apuntan los valores guardados
    fkeys: Vec<String>,
    snames: Vec<String>,
}

fn parse(src: &str) -> Result<Program, String> {
    let t = crate::lexer::lex(src).map_err(|e| format!("Error léxico: {}", e))?;
    crate::parser::Parser::new(t).program().map_err(|e| format!("Error de sintaxis: {}", e))
}

fn info(src: &str) -> Result<Parsed, String> {
    let p = parse(src)?;
    if p.form.is_some() { return Err("`form` no se admite en el modo interactivo".into()); }
    let lambdas = p.funcs.iter().filter(|f| f.name.starts_with("lambda$")).count();
    let declares = !p.imports.is_empty() || !p.structs.is_empty() || !p.funcs.is_empty()
        || p.stmts.iter().any(|s| matches!(s, Stmt::Let { .. }));
    Ok(Parsed {
        funcs: p.funcs.iter().filter(|f| !f.name.starts_with("lambda$")).map(|f| f.name.clone()).collect(),
        structs: p.structs.iter().map(|s| s.name.clone()).collect(),
        stmts: p.stmts.len(), lambdas, declares,
    })
}

/// ¿Hay algo abierto que obligue a seguir leyendo líneas?
fn incomplete(src: &str) -> bool {
    match crate::lexer::lex(src) {
        Err(e) => e.contains("sin cerrar") && e.contains('{'),
        Ok(toks) => {
            let mut d = 0i32;
            for t in toks.iter().filter(|t| t.kind == crate::lexer::Kind::Sym) {
                match t.text.as_str() { "{" | "(" | "[" => d += 1, "}" | ")" | "]" => d -= 1, _ => {} }
            }
            d > 0
        }
    }
}

/// Parte un texto en trozos de nivel superior (para cargar archivos).
fn split(src: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let mut cur = String::new();
    for line in src.lines() {
        let t = line.trim_start();
        // `else` / `catch` en su propia línea siguen al bloque anterior; `@memo` va con su función
        if cur.is_empty() && (t.starts_with("else") || t.starts_with("catch")) {
            if let Some(prev) = out.pop() { cur = prev; }
        }
        cur.push_str(line);
        cur.push('\n');
        if !incomplete(&cur) && !t.starts_with('@') { out.push(std::mem::take(&mut cur)); }
    }
    if !cur.trim().is_empty() { out.push(cur); }
    out
}

/// Ajusta los números de línea de un mensaje para que cuenten desde la entrada actual.
fn relocate(msg: &str, offset: usize) -> String {
    let mut out = String::new();
    let mut rest = msg;
    while let Some(i) = rest.find("línea ") {
        let start = i + "línea ".len();
        out.push_str(&rest[..start]);
        rest = &rest[start..];
        let n: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        let after = &rest[n.len()..];
        match n.parse::<usize>() {
            Ok(v) if !after.starts_with(" de ") && v > offset => out.push_str(&(v - offset).to_string()),
            Ok(_) if !after.starts_with(" de ") => out.push_str(&format!("{} (de algo anterior)", n)),
            _ => out.push_str(&n),
        }
        rest = after;
    }
    out.push_str(rest);
    out
}

/// Reapunta los valores que guardan funciones o structs tras volver a compilar.
fn remap(v: &mut Value, f: &HashMap<usize, usize>, s: &HashMap<usize, usize>) {
    match v {
        Value::Func(id) => { if let Some(n) = f.get(id) { *id = *n; } }
        Value::Closure(id, caps) => {
            if let Some(n) = f.get(id) { *id = *n; }
            for x in Rc::make_mut(caps) { remap(x, f, s); }
        }
        Value::Struct(id, fs) => {
            if let Some(n) = s.get(id) { *id = *n; }
            for x in Rc::make_mut(fs) { remap(x, f, s); }
        }
        Value::Arr(a) => { for x in Rc::make_mut(a) { remap(x, f, s); } }
        Value::Dict(d) => {
            for e in Rc::make_mut(d).ents.iter_mut().flatten() { remap(&mut e.1, f, s); }
        }
        _ => {}
    }
}

impl Session {
    /// Compila las declaraciones guardadas (menos las sustituidas) seguidas de `src`.
    fn compile(&self, base: &[Chunk], src: &str) -> Result<(Program, usize), String> {
        let mut all = String::new();
        for c in base { all.push_str(&c.src); if !c.src.ends_with('\n') { all.push('\n'); } }
        let offset = all.lines().count();
        all.push_str(src);
        crate::modules::reset_names();
        let mut prog = parse(&all).map_err(|e| relocate(&e, offset))?;
        crate::capture::lift(&mut prog);
        let dir = std::env::current_dir().unwrap_or_default();
        let mut prog = crate::modules::link(prog, &dir).map_err(|e| relocate(&e, offset))?;
        let errs = crate::checker::check(&mut prog);
        if !errs.is_empty() {
            return Err(errs.iter().map(|e| format!("Error de tipos: {}", relocate(e, offset))).collect::<Vec<_>>().join("\n"));
        }
        crate::hof::prune(&mut prog);
        Ok((prog, offset))
    }

    /// Nombre de cada función que no cambia al volver a compilar (las anónimas se numeran por orden).
    fn keys(prog: &Program, chunks: &[Chunk]) -> Vec<String> {
        let mut own: Vec<(usize, usize)> = prog.funcs.iter().enumerate()
            .filter_map(|(i, f)| f.name.strip_prefix("lambda$").and_then(|n| n.parse().ok()).map(|n: usize| (n, i)))
            .collect();
        own.sort();
        let slots: Vec<String> = chunks.iter().flat_map(|c| (0..c.lambdas).map(move |k| format!("\u{1}{}:{}", c.id, k))).collect();
        let mut keys: Vec<String> = prog.funcs.iter().map(|f| f.name.clone()).collect();
        for ((_, i), k) in own.into_iter().zip(slots) { keys[i] = k; }
        keys
    }

    /// Ejecuta una entrada (o un archivo). `echo`: si es una expresión con valor, lo muestra.
    fn eval(&mut self, src: &str, echo: bool) -> Result<(), String> {
        let src = format!("{}\n", src.trim_end());
        // cada trozo de nivel superior se recuerda por separado: así se puede redefinir una función suelta
        let mut parts = vec![];
        for part in split(&src) {
            let head = part.trim_start();
            if ["rs", "kt"].iter().any(|k| head.strip_prefix(k).is_some_and(|r| r.trim_start().starts_with('{'))) {
                return Err("los bloques nativos no se admiten en el modo interactivo".into());
            }
            // si un trozo no se entiende suelto, se analiza la entrada entera para dar el error con su línea
            let Ok(i) = info(&part) else { parts.clear(); parts.push((src.clone(), info(&src)?)); break };
            parts.push((part, i));
        }
        let funcs: Vec<&String> = parts.iter().flat_map(|(_, i)| &i.funcs).collect();
        if let Some(s) = parts.iter().flat_map(|(_, i)| &i.structs).find(|s| self.chunks.iter().any(|c| c.structs.contains(s))) {
            return Err(format!("el struct '{}' ya existe: usa .reset para cambiarlo", s));
        }
        // redefinir una función sustituye a la anterior
        let base: Vec<Chunk> = self.chunks.iter().filter(|c| !c.funcs.iter().any(|f| funcs.contains(&f))).cloned().collect();
        let count: usize = parts.iter().map(|(_, i)| i.stmts).sum();
        let mut all = base.clone();
        let mut keep = vec![];
        for (n, (part, i)) in parts.iter().enumerate() {
            let c = Chunk { id: self.next_id + n, src: part.clone(), funcs: i.funcs.clone(), structs: i.structs.clone(), lambdas: i.lambdas };
            if i.declares || i.lambdas > 0 { keep.push(c.clone()); }
            all.push(c);
        }

        let mut run_stmts = count;
        let mut compiled = None;
        let is_expr = echo && count == 1 && matches!(parse(&src)?.stmts.first(), Some(Stmt::Expr(_)));
        if is_expr {
            // si no tiene valor (print, wait, una función sin retorno) falla y se ejecuta tal cual
            let wrapped = format!("let __eco = {}\nprint(__eco)\n", src.trim_end());
            if let Ok(c) = self.compile(&base, &wrapped) { compiled = Some(c); run_stmts = 2; }
        }
        let (prog, offset) = match compiled { Some(c) => c, None => self.compile(&base, &src)? };

        let fkeys = Self::keys(&prog, &all);
        let snames: Vec<String> = prog.structs.iter().map(|s| s.name.clone()).collect();

        let p = Rc::new(lower(&prog).map_err(|e| relocate(&e, offset))?);
        crate::json::set_structs(p.structs.iter().map(|d| (d.name.clone(), d.fields.iter().map(|f| p.names[*f as usize].to_string()).collect())).collect());

        // los valores guardados apuntan a funciones y structs por posición: se reapuntan por nombre
        let index = |old: &[String], new: &[String]| -> HashMap<usize, usize> {
            old.iter().enumerate().filter_map(|(i, n)| new.iter().position(|x| x == n).map(|j| (i, j))).collect()
        };
        let (fm, sm) = (index(&self.fkeys, &fkeys), index(&self.snames, &snames));
        for v in self.vars.values_mut() { remap(v, &fm, &sm); }
        self.fkeys = fkeys;
        self.snames = snames;

        WIN_CLOSED.store(false, Ordering::SeqCst);
        let mut vm = Vm { p: p.clone(), stack: vec![Value::Unit; p.global_slots + p.top_slots], base: p.global_slots, depth: 0, out: BufWriter::new(std::io::stdout()), memo: HashMap::new(), ref_out: Vec::new() };
        let mut known: HashSet<&str> = HashSet::new();
        for (n, s) in &p.vars {
            if let Some(v) = self.vars.remove(n) {
                let i = vm.slot(*s);
                vm.stack[i] = v;
                known.insert(n.as_str());
            }
        }
        // primero las globales de módulos recién importados, después lo que se ha escrito
        let first = p.top.len().saturating_sub(run_stmts);
        let mut result = Ok(());
        for (i, st) in p.top.iter().enumerate() {
            let module_init = i < first && matches!(st, St::Set(sl, _) if p.vars.iter().any(|(n, s)| s == sl && n.contains('.') && !known.contains(n.as_str())));
            if i >= first || module_init {
                if let Err(e) = vm.exec(st) { result = Err(relocate(&e, offset)); break; }
            }
        }
        let _ = vm.out.flush();
        flush_draws();

        let ok = result.is_ok();
        for (n, s) in &p.vars {
            // si ha fallado no se guardan las variables nuevas: su declaración tampoco se recuerda
            if n != "__eco" && (ok || known.contains(n.as_str())) {
                let i = vm.slot(*s);
                let v = std::mem::replace(&mut vm.stack[i], Value::Unit);
                if !self.order.contains(n) { self.order.push(n.clone()); }
                self.vars.insert(n.clone(), v);
            }
        }
        if ok {
            self.chunks = base;
            self.chunks.extend(keep);
            self.next_id += parts.len();
        }
        result
    }

    fn show_vars(&self) {
        // para los structs hacen falta sus nombres de campo: se recompilan las declaraciones
        let Ok((prog, _)) = self.compile(&self.chunks, "") else { return };
        let Ok(p) = lower(&prog) else { return };
        for n in self.order.iter().filter(|n| !n.contains('.')) {
            match self.vars.get(n) {
                Some(Value::Func(_) | Value::Closure(..)) => println!("  {} = <función>", n),
                Some(v) => println!("  {} = {}", n, super::show(&p, v, false)),
                None => {}
            }
        }
    }

    /// Carga un archivo entero como una sola entrada (así las funciones pueden llamarse entre sí en cualquier orden).
    fn load(&mut self, path: &str) -> Result<(), String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("no puedo leer {}: {}", path, e))?;
        self.eval(&text.replace("\r\n", "\n"), false)
    }
}

fn read(prompt: &str) -> Option<String> {
    print!("{}", prompt);
    let _ = std::io::stdout().flush();
    let mut l = String::new();
    match std::io::stdin().read_line(&mut l) {
        Ok(0) | Err(_) => None,
        Ok(_) => Some(l.trim_end_matches(&['\r', '\n'][..]).to_string()),
    }
}

fn new_session() -> Session {
    // `ui` viene ya importado: ui.circle(...), ui.button(...)
    let mut s = Session::default();
    s.chunks.push(Chunk { id: 0, src: "import ui\n".into(), funcs: vec![], structs: vec![], lambdas: 0 });
    s.next_id = 1;
    s
}

fn close_window() {
    // la primera orden puede perderse: se repite hasta que la ventana avisa de que se ha cerrado
    for i in 0..150 {
        if !WIN_OPEN.load(Ordering::SeqCst) { return; }
        if i % 25 == 0 { let _ = crate::gui::eval("window.ipc.postMessage(JSON.stringify({cmd:\"close\"}))"); }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    eprintln!("No he podido cerrar la ventana: ciérrala con la X.");
}

pub fn run(file: Option<String>) {
    set_asset_base(&std::env::current_dir().unwrap_or_default().join("repl.sb").to_string_lossy());
    reset_ui();
    crate::native::reset();
    ISPK.store(true, Ordering::SeqCst);
    let mut s = new_session();
    println!("ISPK: spk interactivo. .ayuda para los comandos, .salir para salir.");
    if let Some(f) = file { if let Err(e) = s.load(&f) { eprintln!("{}", e); } }
    let mut num = 1;
    while let Some(mut entry) = read(&format!("ispk:{:03}> ", num)) {
        let cmd = entry.trim().to_string();
        let (word, arg) = cmd.split_once(' ').map(|(a, b)| (a, b.trim())).unwrap_or((cmd.as_str(), ""));
        match word {
            "" => continue,
            ".salir" | ".exit" | "exit" | "salir" => break,
            ".ayuda" | ".help" => { println!("{}", AYUDA); continue; }
            ".cerrar" => { close_window(); continue; }
            ".abrir" => {
                let ruta = arg.trim_matches(|c| c == '"' || c == '\'');
                if ruta.is_empty() { println!("Uso: .abrir ruta"); }
                else if let Err(e) = s.eval(&format!("ui.open({:?})", ruta), false) { eprintln!("{}", e); }
                continue;
            }
            ".reset" => { close_window(); s = new_session(); crate::native::reset(); println!("Sesión vacía."); continue; }
            ".vars" => { s.show_vars(); continue; }
            ".funcs" => {
                for c in &s.chunks {
                    for f in &c.funcs { println!("  func {}", f); }
                    for t in &c.structs { println!("  struct {}", t); }
                }
                continue;
            }
            ".load" => {
                if let Err(e) = s.load(arg.trim_matches('"')) { eprintln!("{}", e); }
                continue;
            }
            _ if word.starts_with('.') && !word[1..].starts_with(|c: char| c.is_ascii_digit()) => { println!("No conozco {}. Escribe .ayuda", word); continue; }
            _ => {}
        }
        num += 1;
        // una línea vacía corta una entrada a medias
        while incomplete(&entry) {
            match read("    ...> ") {
                Some(l) if !l.trim().is_empty() => { entry.push('\n'); entry.push_str(&l); }
                _ => break,
            }
        }
        if let Err(e) = s.eval(&entry, true) { eprintln!("{}", e); }
    }
}

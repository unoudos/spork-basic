use crate::ast::*;
use crate::forms;
use crate::lexer::*;

type R<T> = Result<T, String>;

/// ¿alguna asignación del cuerpo escribe en `v` o en un campo/elemento suyo?
fn assigns_to(body: &[Stmt], v: &str) -> bool {
    fn root(e: &Expr) -> Option<&str> {
        match &e.k { EK::Var(n) => Some(n), EK::Field(b, _) | EK::Index(b, _) => root(b), _ => None }
    }
    body.iter().any(|s| match s {
        Stmt::Assign { target, .. } => root(target) == Some(v),
        Stmt::If { then, els, .. } => assigns_to(then, v) || assigns_to(els, v),
        Stmt::While { body, .. } | Stmt::Range { body, .. } | Stmt::Each { body, .. } => assigns_to(body, v),
        Stmt::Try { body, handler, .. } => assigns_to(body, v) || assigns_to(handler, v),
        _ => false,
    })
}

pub struct Parser { t: Vec<Token>, p: usize, no_struct: bool, lifted: Vec<FuncDef>, nlam: usize, owner: Option<String>, extra: Vec<Stmt> }

fn prec(op: &str) -> Option<u8> {
    Some(match op {
        "||" => 1, "&&" => 2, "==" | "!=" => 3,
        "<" | ">" | "<=" | ">=" => 4, "+" | "-" => 5, "*" | "/" | "%" => 6,
        _ => return None,
    })
}

impl Parser {
    pub fn new(t: Vec<Token>) -> Self { Parser { t, p: 0, no_struct: false, lifted: vec![], nlam: 0, owner: None, extra: vec![] } }

    fn peek(&self) -> &Token { &self.t[self.p.min(self.t.len() - 1)] }
    fn at(&self, n: usize) -> &Token { &self.t[(self.p + n).min(self.t.len() - 1)] }
    fn next(&mut self) -> Token {
        let t = self.peek().clone();
        if self.p < self.t.len() - 1 { self.p += 1; }
        t
    }
    fn is_sym(&self, s: &str) -> bool { let t = self.peek(); t.kind == Kind::Sym && t.text == s }
    fn is_kw(&self, s: &str) -> bool { let t = self.peek(); t.kind == Kind::Kw && t.text == s }
    fn eat_sym(&mut self, s: &str) -> bool { if self.is_sym(s) { self.next(); true } else { false } }
    fn err(&self, m: &str) -> String {
        let t = self.peek();
        let found = if t.kind == Kind::Eof { "fin de archivo" } else { t.text.as_str() };
        format!("línea {}: {} (encontrado '{}')", t.line, m, found)
    }
    fn expect_sym(&mut self, s: &str) -> R<Token> {
        if self.is_sym(s) { Ok(self.next()) } else { Err(self.err(&format!("se esperaba '{}'", s))) }
    }
    fn ident(&mut self) -> R<String> {
        if self.peek().kind == Kind::Ident { Ok(self.next().text) } else { Err(self.err("se esperaba un nombre")) }
    }

    pub fn program(&mut self) -> R<Program> {
        let mut prog = Program { imports: vec![], structs: vec![], funcs: vec![], stmts: vec![], form: None };
        while self.peek().kind != Kind::Eof {
            if self.is_kw("struct") { let s = self.struct_def()?; prog.structs.push(s); }
            else if self.is_import() { self.import_stmt(&mut prog.imports)?; }
            else if self.is_form_line(prog.form.is_some()) { self.form_line(&mut prog.form)?; }
            else if self.is_sym("@") {
                self.next(); // '@'
                let name = self.ident()?;
                if name == "native" {
                    self.expect_sym("(")?;
                    if self.peek().kind != Kind::Str { return Err(self.err("se esperaba el nombre de la función incorporada entre comillas")); }
                    let target = self.next().text;
                    self.expect_sym(")")?;
                    if !self.is_kw("func") { return Err(self.err("se esperaba 'func' después de @native(...)")); }
                    let mut f = self.func_def()?;
                    f.native = Some(target);
                    prog.funcs.push(f);
                    continue;
                }
                if name == "acelera" {
                    self.expect_sym("(")?;
                    if self.peek().kind != Kind::Str { return Err(self.err("se esperaba el nombre del núcleo entre comillas")); }
                    let target = self.next().text;
                    self.expect_sym(")")?;
                    if !["matmul", "matmul_mat", "punto", "raiz", "suma"].contains(&target.as_str()) { return Err(self.err("@acelera: núcleo desconocido (hay \"matmul\", \"matmul_mat\", \"punto\", \"raiz\" y \"suma\")")); }
                    // @fast puede ir detrás, para las salidas y el caso en que no se acelera
                    let mut fast = false;
                    if self.is_sym("@") {
                        self.next();
                        if self.ident()? != "fast" { return Err(self.err("después de @acelera solo puede ir @fast")); }
                        fast = true;
                    }
                    if !self.is_kw("func") { return Err(self.err("se esperaba 'func' después de @acelera(...)")); }
                    let mut f = self.func_def()?;
                    f.accel = Some(target);
                    f.fast = fast;
                    prog.funcs.push(f);
                    continue;
                }
                if name != "memo" && name != "fast" {
                    return Err(self.err("decorador no soportado (solo @memo, @fast, @native y @acelera)"));
                }
                if !self.is_kw("func") {
                    return Err(self.err(&format!("se esperaba 'func' después de @{}", name)));
                }
                let mut f = self.func_def()?;
                if name == "fast" { f.fast = true; } else { f.memo = true; }
                prog.funcs.push(f);
            }
            else if self.is_kw("func") && self.at(1).kind == Kind::Ident { let f = self.func_def()?; prog.funcs.push(f); }
            else if self.is_kw("global") {
                let gline = self.next().line;
                if !(self.is_kw("let") || self.is_kw("var")) {
                    return Err(self.err("se esperaba 'let' o 'var' después de 'global'"));
                }
                let mutable = self.next().text == "var";
                let mut v = self.decl_list(mutable, true, gline)?;
                let first = v.remove(0);
                prog.stmts.push(first);
                prog.stmts.extend(v);
            }
            else { let mut s = self.stmt()?; let c = self.window_options(&mut s); prog.stmts.push(s); prog.stmts.extend(c); prog.stmts.extend(std::mem::take(&mut self.extra)); }
        }
        prog.funcs.extend(std::mem::take(&mut self.lifted));
        Ok(prog)
    }

    /// Una declaración `[tipo] nombre [: tipo] = expr`.
    fn one_decl(&mut self, mutable: bool, global: bool, line: usize) -> R<Stmt> {
        let ty = if self.typed_decl() { Some(self.ty()?) } else { None };
        let name = self.ident()?;
        let ty = if ty.is_none() && self.eat_sym(":") { Some(self.ty()?) } else { ty }; // let x: int = 1
        self.expect_sym("=")?;
        let init = self.expr(0)?;
        Ok(Stmt::Let { name, ty, mutable, global, init, line })
    }

    /// `let a = 1`, `let a = 1, b = 2` (también en varias líneas) y `let { a = 1  b = 2 }`.
    fn decl_list(&mut self, mutable: bool, global: bool, line: usize) -> R<Vec<Stmt>> {
        let mut v = vec![];
        let bloque = self.is_sym("{") && !(self.at(2).kind == Kind::Sym && self.at(2).text == ":");
        if bloque {
            self.next();
            let saved = self.no_struct;
            self.no_struct = false;
            while !self.is_sym("}") {
                if self.peek().kind == Kind::Eof { return Err(self.err("falta '}' en el bloque let")); }
                let l = self.peek().line;
                v.push(self.one_decl(mutable, global, l)?);
                self.eat_sym(",");
            }
            self.next();
            self.no_struct = saved;
            if v.is_empty() { return Err(self.err("bloque let vacío")); }
        } else {
            v.push(self.one_decl(mutable, global, line)?);
            while self.eat_sym(",") {
                let l = self.peek().line;
                v.push(self.one_decl(mutable, global, l)?);
            }
        }
        Ok(v)
    }

    /// ¿empieza aquí un tipo explícito (`[int] x`, `Punto p`, `modulo.Punto p`)?
    fn typed_decl(&self) -> bool {
        self.is_sym("[") || self.is_sym("{") || (self.is_kw("func") && self.at(1).kind == Kind::Sym && self.at(1).text == "(")
            || (self.peek().kind == Kind::Ident && (self.at(1).kind == Kind::Ident
            || (self.at(1).kind == Kind::Sym && self.at(1).text == "." && self.at(2).kind == Kind::Ident && self.at(3).kind == Kind::Ident)))
    }

    /// `form "Título" 390 350` y, después, las líneas `button Button1 "Texto" x y [ancho alto]` (todas contextuales).
    fn is_form_line(&self, in_form: bool) -> bool {
        let (t, n) = (self.peek(), self.at(1));
        if t.kind != Kind::Ident { return false; }
        if (t.text == "window" || t.text == "form") && n.line == t.line && n.kind == Kind::Str { return true; }
        if in_form && t.text == "space" && (n.line != t.line || n.kind == Kind::Eof || n.kind == Kind::Int || (n.kind == Kind::Sym && n.text == "(")) { return true; }
        // dentro de un formulario: `button ok "Ok"`, `button "Ok"`, `textbox 16 40` o solo `textbox`
        in_form && forms::word_kind(&t.text).is_some()
            && (n.line != t.line || n.kind == Kind::Eof || matches!(n.kind, Kind::Ident | Kind::Str | Kind::Int))
    }

    /// Enteros de la misma línea, con comas opcionales.
    fn line_ints(&mut self, line: usize) -> R<Vec<i64>> {
        let mut v = vec![];
        while self.peek().line == line && self.peek().kind == Kind::Int {
            v.push(self.next().text.parse().map_err(|_| format!("línea {}: número demasiado grande", line))?);
            if self.is_sym(",") && self.peek().line == line { self.next(); }
        }
        Ok(v)
    }

    fn form_line(&mut self, form: &mut Option<forms::Form>) -> R<()> {
        let t = self.next();
        let line = t.line;
        if t.text == "form" || t.text == "window" {
            if form.is_some() { return Err(format!("línea {}: solo puede haber un 'window' o 'form'", line)); }
            let title = self.next().text;
            if self.is_sym(",") && self.peek().line == line { self.next(); }
            let n = self.line_ints(line)?;
            let size = match n.len() { 0 => None, 2 => Some((n[0], n[1])), _ => return Err(format!("línea {}: se esperaba: window \"Título\" ancho alto", line)) };
            let (mut dark, mut center, mut svg) = (false, false, false);
            let mut accent = String::new();   // color de acento: verde | azul | ambar | azulado | estandar
            let (mut back, mut image) = (String::new(), String::new());
            while self.peek().line == line && self.peek().kind == Kind::Ident && matches!(self.peek().text.as_str(), "dark" | "center" | "svg" | "back" | "image" | "verde" | "azul" | "ambar" | "azulado" | "estandar") {
                match self.next().text.as_str() {
                    "dark" => dark = true, "svg" => svg = true, "center" => center = true,
                    a @ ("verde" | "azul" | "ambar" | "azulado" | "estandar") => accent = a.to_string(),
                    k => {
                        // back "#202030"  ·  image "fondo.png"
                        if self.peek().line != line || self.peek().kind != Kind::Str { return Err(format!("línea {}: se esperaba: {} \"texto\"", line, k)); }
                        let v = self.next().text;
                        if k == "back" { back = v; } else { image = v; }
                    }
                }
            }
            *form = Some(forms::Form { title, size, dark, center, svg, controls: vec![], back, image, accent });
        } else if t.text == "space" {
            // `space 20`, `space(20)` o `space()` (16): deja ese hueco debajo del control anterior (solo cuenta en los apilados)
            let paren = self.peek().line == line && self.eat_sym("(");
            let n = self.line_ints(line)?;
            if paren && !(self.peek().line == line && self.eat_sym(")")) { return Err(format!("línea {}: falta el ')' de space(", line)); }
            if n.len() > 1 { return Err(format!("línea {}: se esperaba: space alto", line)); }
            let n = vec![n.first().copied().unwrap_or(16)];
            match form.as_mut().unwrap().controls.last_mut() {
                Some(c) => c.gap_after += n[0],
                None => return Err(format!("línea {}: 'space' va después de un control", line)),
            }
        } else {
            let (kind, variant) = forms::word_kind(&t.text).unwrap();
            // sin nombre, el control se llama como su tipo: button, button2, button3…
            let named = self.peek().line == line && self.peek().kind == Kind::Ident && !(kind == forms::Kind::Timer && self.peek().text == "off");
            let name = if named { self.next().text } else {
                let used = &form.as_ref().unwrap().controls;
                let mut name = t.text.clone();
                let mut i = 2;
                while used.iter().any(|c| c.name == name) { name = format!("{}{}", t.text, i); i += 1; }
                name
            };
            let mut c = forms::Control::new(kind, name.clone(), line);
            c.variant = variant;
            if matches!(kind, forms::Kind::Label | forms::Kind::Button | forms::Kind::Checkbox) { c.text = name; }
            if self.peek().line == line && self.peek().kind == Kind::Str { c.text = self.next().text; }
            if kind == forms::Kind::Slider && self.peek().line == line && self.at(1).text == ".." {
                // slider S1 0..100 = 50
                let lo = self.next().text.parse().unwrap_or(0);
                self.next();
                if self.peek().kind != Kind::Int { return Err(self.err("se esperaba el máximo del slider (0..100)")); }
                let hi = self.next().text.parse().unwrap_or(100);
                let mut val = lo;
                if self.peek().line == line && self.eat_sym("=") { val = self.next().text.parse().unwrap_or(lo); }
                c.range = (lo, hi, val);
            }
            let n = self.line_ints(line)?;
            if kind == forms::Kind::Timer {
                match n.len() { 1 => c.interval = n[0], 0 => {}, _ => return Err(format!("línea {}: se esperaba: timer Nombre milisegundos [off]", line)) }
                if self.peek().line == line && self.peek().kind == Kind::Ident && self.peek().text == "off" { self.next(); c.enabled = false; }
            } else {
                match n.len() {
                    0 => {}
                    2 => c.pos = Some((n[0], n[1])),
                    4 => { c.pos = Some((n[0], n[1])); c.size = Some((n[2], n[3])); }
                    _ => return Err(format!("línea {}: se esperaba: x y   o   x y ancho alto", line)),
                }
            }
            // radio R1 "A" 16 40 group 2   (varios grupos de radios)
            // …y los colores propios, en cualquier orden:  back "#336699"  color "#ffffff"
            while kind != forms::Kind::Timer && self.peek().line == line && self.peek().kind == Kind::Ident {
                let w = self.peek().text.clone();
                if w == "group" && variant == "radio" {
                    self.next();
                    let g = self.peek();
                    if g.line != line || !matches!(g.kind, Kind::Ident | Kind::Int | Kind::Str) { return Err(format!("línea {}: se esperaba: group nombre", line)); }
                    c.group = self.next().text;
                } else if (w == "back" || w == "color") && self.at(1).line == line && self.at(1).kind == Kind::Str {
                    self.next();
                    let v = self.next().text;
                    if w == "back" { c.back = v; } else { c.fore = v; }
                } else { break; }
            }
            form.as_mut().unwrap().controls.push(c);
        }
        if self.peek().kind != Kind::Eof && self.peek().line == line { return Err(self.err("sobra texto en la línea del formulario")); }
        Ok(())
    }

    /// `import a b` / `from a import b`: contextual (`import` y `from` siguen valiendo como nombres de variable).
    fn is_import(&self) -> bool {
        let t = self.peek();
        t.kind == Kind::Ident
            && ((t.text == "import" && matches!(self.at(1).kind, Kind::Ident | Kind::Str) && self.at(1).line == t.line)
                || (t.text == "from" && matches!(self.at(1).kind, Kind::Ident | Kind::Str) && self.at(2).kind == Kind::Ident && self.at(2).text == "import"))
    }

    /// `mat` (librería) o `"ruta/archivo"` (archivo): (nombre, ruta)
    fn import_target(&mut self) -> R<(String, Option<String>)> {
        if self.peek().kind != Kind::Str { return Ok((self.ident()?, None)); }
        let path = self.next().text;
        let base = path.rsplit(|c| c == '/' || c == '\\').next().unwrap_or("");
        let stem = base.strip_suffix(".sb").unwrap_or(base);
        if stem.is_empty() { return Err(self.err("falta el nombre del archivo en 'import'")); }
        let mut name: String = stem.chars().map(|c| if c.is_alphanumeric() || c == '_' { c } else { '_' }).collect();
        if name.starts_with(|c: char| c.is_numeric()) { name.insert(0, '_'); }
        Ok((name, Some(path)))
    }

    fn import_stmt(&mut self, out: &mut Vec<Import>) -> R<()> {
        let line = self.peek().line;
        let from = self.next().text == "from";
        if from {
            let (module, file) = self.import_target()?;
            self.next(); // 'import'
            let mut names = vec![];
            while self.peek().kind == Kind::Ident && self.peek().line == line {
                let n = self.ident()?;
                let alias = if self.peek().kind == Kind::Ident && self.peek().text == "as" && self.at(1).kind == Kind::Ident {
                    self.next();
                    Some(self.ident()?)
                } else { None };
                names.push((n, alias));
                self.eat_sym(",");
            }
            if names.is_empty() { return Err(self.err("se esperaba al menos un nombre después de 'import'")); }
            out.push(Import { module, file, alias: None, names, line });
            return Ok(());
        }
        let mut first = true;
        while matches!(self.peek().kind, Kind::Ident | Kind::Str) && self.peek().line == line {
            let (module, file) = self.import_target()?;
            let alias = if self.peek().kind == Kind::Ident && self.peek().text == "as" && self.at(1).kind == Kind::Ident && self.at(1).line == line {
                if !first { return Err(self.err("con 'as' solo se puede importar un módulo por línea")); }
                self.next();
                Some(self.ident()?)
            } else { None };
            if alias.is_some() && !first { return Err(self.err("con 'as' solo se puede importar un módulo por línea")); }
            if alias.is_some() && matches!(self.peek().kind, Kind::Ident | Kind::Str) && self.peek().line == line {
                return Err(self.err("con 'as' solo se puede importar un módulo por línea"));
            }
            out.push(Import { module, file, alias, names: vec![], line });
            first = false;
        }
        Ok(())
    }

    fn ty(&mut self) -> R<Type> {
        // tipo función: fn(float, int) -> float   (solo como parámetro)
        if self.is_kw("func") && self.at(1).kind == Kind::Sym && self.at(1).text == "(" {
            self.next();
            self.next();
            let mut ps = vec![];
            while !self.is_sym(")") {
                if self.peek().kind == Kind::Eof { return Err(self.err("tipo fn sin cerrar")); }
                ps.push(self.ty()?);
                self.eat_sym(",");
            }
            self.next();
            let r = if self.eat_sym("->") { self.ty()? } else { Type::Void };
            return Ok(Type::Func(ps, Box::new(r)));
        }
        if self.eat_sym("[") {
            let t = self.ty()?;
            self.expect_sym("]")?;
            return Ok(Type::Arr(Box::new(t)));
        }
        if self.eat_sym("{") {
            let k = self.ty()?;
            if !matches!(k, Type::Str | Type::Int) { return Err(self.err("la clave de un diccionario debe ser string o int")); }
            self.expect_sym(":")?;
            let v = self.ty()?;
            self.expect_sym("}")?;
            return Ok(Type::Dict(Box::new(k), Box::new(v)));
        }
        let mut n = self.ident()?;
        if self.is_sym(".") && self.at(1).kind == Kind::Ident {
            self.next();
            n = format!("{}.{}", n, self.ident()?);
        }
        Ok(match n.as_str() {
            "int" => Type::Int, "float" => Type::Float, "string" | "str" => Type::Str, "bool" => Type::Bool, "json" => Type::Json,
            _ => Type::Struct(n),
        })
    }

    fn struct_def(&mut self) -> R<StructDef> {
        let line = self.next().line;
        let name = self.ident()?;
        self.expect_sym("{")?;
        let mut fields = vec![];
        let mut defaults = vec![];
        while !self.is_sym("}") {
            if self.peek().kind == Kind::Eof { return Err(self.err("struct sin cerrar")); }
            // método: `func mueve(self, float dt) { ... }` es la función `Struct__mueve(Struct self, float dt)`
            if self.is_kw("func") && self.at(1).kind == Kind::Ident {
                self.owner = Some(name.clone());
                let f = self.func_def();
                self.owner = None;
                self.lifted.push(f?);
                continue;
            }
            let t = self.ty()?;
            let n = self.ident()?;
            // valor por defecto: `float vx = 0.0`
            if self.eat_sym("=") {
                let saved = self.no_struct;
                self.no_struct = false;
                let d = self.expr(0);
                self.no_struct = saved;
                defaults.push((n.clone(), d?));
            }
            fields.push((n, t.clone()));
            // `float x, y, vx = 0.0`: los nombres siguientes comparten el tipo (los de otro tipo llevan el suyo)
            while self.eat_sym(",") {
                let sig = self.peek();
                let es_nombre = sig.kind == Kind::Ident && !{ let a = self.at(1); (a.kind == Kind::Ident && a.line == sig.line) || (a.kind == Kind::Sym && a.text == "." && self.at(2).kind == Kind::Ident && self.at(3).kind == Kind::Ident) };
                if !es_nombre { break; }
                let n2 = self.ident()?;
                if self.eat_sym("=") {
                    let saved = self.no_struct;
                    self.no_struct = false;
                    let d = self.expr(0);
                    self.no_struct = saved;
                    defaults.push((n2.clone(), d?));
                }
                fields.push((n2, t.clone()));
            }
        }
        self.next();
        Ok(StructDef { name, fields, line, defaults })
    }

    fn func_def(&mut self) -> R<FuncDef> {
        let line = self.next().line;
        let mut name = self.ident()?;
        let owner = self.owner.clone();
        if let Some(o) = &owner { name = format!("{}__{}", o, name); }
        // evento de un control: `fn boton.click { }` es lo mismo que `func boton_Click() { }`
        let event = self.eat_sym(".");
        if event {
            let ev = self.ident()?;
            let kind = match ev.to_lowercase().as_str() {
                "click" => "Click", "change" => "Change", "tick" | "timer" => "Timer", "load" => "Load",
                _ => return Err(format!("línea {}: evento desconocido '.{}' (hay click, change, tick y load)", line, ev)),
            };
            name = if kind == "Load" && matches!(name.to_lowercase().as_str(), "window" | "form") { "Form_Load".to_string() } else { format!("{}_{}", name, kind) };
        }
        // en un evento los paréntesis vacíos son opcionales
        if event && self.is_sym("{") {
            let body = self.block()?;
            return Ok(FuncDef { name, params: vec![], ret: Type::Void, body, memo: false, refs: vec![], fast: false, native: None, accel: None, line });
        }
        self.expect_sym("(")?;
        let mut params = vec![];
        let mut refs = vec![];
        let mut is_method = false;
        let mut ref_self = false;
        if let Some(o) = &owner {
            // `ref self`: fuerza que `self` sea ref (p. ej. si el método pasa self.campo a un parámetro ref)
            if self.peek().text == "ref" && self.at(1).kind == Kind::Ident && self.at(1).text == "self" {
                self.next();
                ref_self = true;
            }
            // `self` es opcional al declarar: dentro de un struct toda `func` es un método
            if self.peek().kind == Kind::Ident && self.peek().text == "self" {
                self.next();
                self.eat_sym(",");
            }
            params.push(("self".to_string(), Type::Struct(o.clone())));
            is_method = true;
        }
        while !self.is_sym(")") {
            if self.peek().kind == Kind::Eof { return Err(self.err("parámetros sin cerrar")); }
            // `ref [float] salida`: el parámetro es un array que la función puede modificar
            let is_ref = self.peek().text == "ref" && self.at(1).kind == Kind::Sym && (self.at(1).text == "[" || self.at(1).text == "{");
            // `ref Paseo w`: también un struct (sus campos array se pueden pasar como ref)
            let is_ref = is_ref || (self.peek().text == "ref" && self.at(1).kind == Kind::Ident && self.at(2).kind == Kind::Ident);
            if is_ref { self.next(); }
            let t = self.ty()?;
            let n = self.ident()?;
            self.eat_sym(",");
            if is_ref { refs.push(n.clone()); }
            params.push((n, t));
        }
        self.next();
        let ret = if self.eat_sym("->") { self.ty()? } else { Type::Void };
        // las declaraciones @native no llevan cuerpo
        let body = if self.is_sym("{") { self.block()? } else { vec![] };
        // `self` se pasa como ref solo si el método lo modifica
        if is_method && (ref_self || assigns_to(&body, "self")) { refs.push("self".to_string()); }
        Ok(FuncDef { name, params, ret, body, memo: false, refs, fast: false, native: None, accel: None, line })
    }

    fn block(&mut self) -> R<Vec<Stmt>> {
        self.expect_sym("{")?;
        let saved = self.no_struct;
        self.no_struct = false;
        let mut v = vec![];
        while !self.is_sym("}") {
            if self.peek().kind == Kind::Eof { return Err(self.err("falta '}'")); }
            let mut s = self.stmt()?;
            let c = self.window_options(&mut s);
            v.push(s);
            v.extend(c);
            v.extend(std::mem::take(&mut self.extra));
        }
        self.next();
        self.no_struct = saved;
        Ok(v)
    }

    /// `window("Título", 420, 440, center, svg)` (o `ui.window(...)`, o con las opciones detrás del paréntesis):
    /// quita las opciones y añade un `ui_theme("…")` por cada una. `center` centra lo dibujado y los controles;
    /// `svg` dibuja en vectorial en vez de en un lienzo (HTML y Kotlin).
    fn window_options(&mut self, s: &mut Stmt) -> Vec<Stmt> {
        let mut out = vec![];
        let Stmt::Expr(e) = s else { return out };
        let EK::Call(n, args) = &mut e.k else { return out };
        if n != "window" && !n.ends_with(".window") { return out; }
        let known = |w: &str| matches!(w, "center" | "svg");
        let mut opts = vec![];
        while args.len() > 3 && matches!(&args[args.len() - 1].k, EK::Var(v) | EK::Str(v) if known(v)) {
            let a = args.pop().unwrap();
            if let EK::Var(v) | EK::Str(v) = &a.k { opts.insert(0, (v.clone(), a.line)); }
        }
        loop {
            let t = self.peek();
            if !(t.kind == Kind::Ident && known(&t.text) && self.p > 0 && t.line == self.t[self.p - 1].line) { break; }
            let t = self.next();
            opts.push((t.text, t.line));
            if self.is_sym(",") && self.peek().line == t.line { self.next(); }
        }
        for (name, line) in opts {
            let arg = Expr { k: EK::Str(name.into()), line };
            out.push(Stmt::Expr(Expr { k: EK::Call("ui_theme".into(), vec![arg]), line }));
        }
        out
    }

    fn cond(&mut self) -> R<Expr> {
        let saved = self.no_struct;
        self.no_struct = true;
        let e = self.expr(0);
        self.no_struct = saved;
        e
    }

    /// ¿Empieza aquí un `case sujeto { when ... }`? Si no (una variable o función llamada `case`), no consume nada.
    fn case_head(&mut self) -> Option<Expr> {
        let (p, nlam, lifted) = (self.p, self.nlam, self.lifted.len());
        self.next(); // 'case'
        if let Ok(e) = self.cond() {
            let arm = |t: &Token| (t.kind == Kind::Ident && t.text == "when") || (t.kind == Kind::Kw && t.text == "else");
            if self.is_sym("{") && arm(self.at(1)) { self.next(); return Some(e); }
        }
        self.p = p;
        self.nlam = nlam;
        self.lifted.truncate(lifted);
        None
    }

    /// Se traduce a `if / else if`, así vale igual en todos los destinos. El sujeto se calcula una sola vez.
    fn case_stmt(&mut self, subject: Expr, line: usize) -> R<Stmt> {
        let bin = |op: &str, a: Expr, b: Expr| { let l = b.line; Expr { k: EK::Bin(op.to_string(), Box::new(a), Box::new(b)), line: l } };
        let (name, bind) = match &subject.k {
            EK::Var(v) => (v.clone(), None),
            _ => {
                let tmp = format!("it${}", self.nlam);
                self.nlam += 1;
                (tmp.clone(), Some(Stmt::Let { name: tmp, ty: None, mutable: false, global: false, init: subject, line }))
            }
        };
        let mut arms = vec![];
        let mut other = vec![];
        while !self.is_sym("}") {
            if self.is_kw("else") {
                self.next();
                other = self.block()?;
                if !self.is_sym("}") { return Err(self.err("'else' tiene que ser lo último del 'case'")); }
                break;
            }
            if !(self.peek().kind == Kind::Ident && self.peek().text == "when") { return Err(self.err("se esperaba 'when', 'else' o '}' en el 'case'")); }
            self.next();
            let mut test: Option<Expr> = None;
            loop {
                let v = self.cond()?;
                let var = Expr { k: EK::Var(name.clone()), line: v.line };
                let one = if self.is_sym("..") || self.is_sym("..=") {
                    let op = if self.next().text == "..=" { "<=" } else { "<" };
                    let to = self.cond()?;
                    bin("&&", bin(">=", var.clone(), v), bin(op, var, to))
                } else {
                    bin("==", var, v)
                };
                test = Some(match test { Some(t) => bin("||", t, one), None => one });
                if !self.eat_sym(",") { break; }
            }
            let body = self.block()?;
            arms.push((test.unwrap(), body));
        }
        self.next(); // '}'
        let mut chain = other;
        for (cond, then) in arms.into_iter().rev() { chain = vec![Stmt::If { cond, then, els: chain }]; }
        // una sola sentencia delante (la del sujeto, si hace falta) y el `if` detrás
        let mut out = match chain.as_slice() {
            [Stmt::If { .. }] => chain,
            _ => vec![Stmt::If { cond: Expr { k: EK::Bool(true), line }, then: chain, els: vec![] }],
        };
        match bind {
            Some(b) => { self.extra.extend(out); Ok(b) }
            None => Ok(out.remove(0)),
        }
    }

    fn stmt(&mut self) -> R<Stmt> {
        let line = self.peek().line;
        if self.is_kw("let") || self.is_kw("var") {
            let mutable = self.next().text == "var";
            let mut v = self.decl_list(mutable, false, line)?;
            let first = v.remove(0);
            self.extra.extend(v);
            return Ok(first);
        }
        if self.is_kw("if") {
            self.next();
            let cond = self.cond()?;
            let then = self.block()?;
            let mut els = vec![];
            if self.is_kw("else") {
                self.next();
                if self.is_kw("if") { els = vec![self.stmt()?]; } else { els = self.block()?; }
            }
            return Ok(Stmt::If { cond, then, els });
        }
        // `loop { ... }` = `while true { ... }` (palabra contextual: fuera de este uso `loop` sigue siendo un nombre)
        if { let t = self.peek(); t.kind == Kind::Ident && t.text == "loop" } && { let n = &self.t[(self.p + 1).min(self.t.len() - 1)]; n.kind == Kind::Sym && n.text == "{" } {
            let line = self.peek().line;
            self.next();
            let body = self.block()?;
            return Ok(Stmt::While { cond: Expr { k: EK::Bool(true), line }, body });
        }
        // `case x { when 1, 2 { } when 3..=5 { } else { } }` (`case` y `when` solo son palabras especiales aquí)
        if self.peek().kind == Kind::Ident && self.peek().text == "case" {
            if let Some(subject) = self.case_head() { return self.case_stmt(subject, line); }
        }
        if self.is_kw("while") {
            self.next();
            let cond = self.cond()?;
            let body = self.block()?;
            return Ok(Stmt::While { cond, body });
        }
        if self.is_kw("for") {
            self.next();
            // `for ref e in lista { e.x += 1 }`: el elemento se modifica en la propia lista
            let by_ref = self.peek().kind == Kind::Ident && self.peek().text == "ref" && self.at(1).kind == Kind::Ident && self.at(2).kind == Kind::Kw && self.at(2).text == "in";
            if by_ref { self.next(); }
            let var = self.ident()?;
            let var2 = if self.eat_sym(",") { Some(self.ident()?) } else { None };
            if !self.is_kw("in") { return Err(self.err("se esperaba 'in'")); }
            self.next();
            let a = self.cond()?;
            if by_ref {
                fn place(e: &Expr) -> bool { match &e.k { EK::Var(_) => true, EK::Field(b, _) | EK::Index(b, _) => place(b), _ => false } }
                if !place(&a) || var2.is_some() { return Err(self.err("for ref necesita una variable o un campo de variable (for ref e in lista)")); }
                // for ref e in L { ... e ... }  ==>  for it in 0..len(L) { ... L[it] ... }
                let it = format!("it${}", self.nlam);
                self.nlam += 1;
                let mut body = self.block()?;
                let (ia, iv) = (a.clone(), it.clone());
                crate::hof::for_exprs(&mut body, &mut |e: &mut Expr| {
                    let l = e.line;
                    let elem = || Expr { k: EK::Index(Box::new(ia.clone()), Box::new(Expr { k: EK::Var(iv.clone()), line: l })), line: l };
                    if matches!(&e.k, EK::Var(n) if *n == var) {
                        *e = elem();
                    } else if let EK::Call(n, args) = &mut e.k {
                        // `e.metodo(...)` se lee como llamada `e.metodo` de un módulo: aquí es un método del elemento
                        if let Some(m) = n.strip_prefix(&format!("{}.", var)) {
                            let m = m.to_string();
                            args.insert(0, elem());
                            *n = method_name(&m);
                        }
                    }
                });
                let to = Expr { k: EK::Call("len".into(), vec![a]), line };
                return Ok(Stmt::Range { var: it, from: Expr { k: EK::Int(0), line }, to, body });
            }
            if let Some(v2) = var2 {
                // for k, v in d { ... }  ==>  { let it = d; for k in it { let v = it[k]; ... } }
                let tmp = format!("it${}", self.nlam);
                self.nlam += 1;
                let tv = |l: usize| Expr { k: EK::Var(tmp.clone()), line: l };
                let mut body = self.block()?;
                let get = Expr { k: EK::Index(Box::new(tv(line)), Box::new(Expr { k: EK::Var(var.clone()), line })), line };
                body.insert(0, Stmt::Let { name: v2, ty: None, mutable: false, global: false, init: get, line });
                let each = Stmt::Each { var, iter: tv(line), body };
                let bind = Stmt::Let { name: tmp.clone(), ty: None, mutable: false, global: false, init: a, line };
                return Ok(Stmt::If { cond: Expr { k: EK::Bool(true), line }, then: vec![bind, each], els: vec![] });
            }
            // `a..b` no incluye el final; `a..=b` sí (es `a..b + 1`)
            let inclusive = self.is_sym("..=");
            if inclusive || self.is_sym("..") {
                self.next();
                let mut b = self.cond()?;
                if inclusive { let l = b.line; b = Expr { k: EK::Bin("+".to_string(), Box::new(b), Box::new(Expr { k: EK::Int(1), line: l })), line: l }; }
                let body = self.block()?;
                return Ok(Stmt::Range { var, from: a, to: b, body });
            }
            let body = self.block()?;
            return Ok(Stmt::Each { var, iter: a, body });
        }
        if self.is_kw("try") {
            self.next();
            let body = self.block()?;
            if !self.is_kw("catch") { return Err(self.err("se esperaba 'catch' después de 'try { ... }'")); }
            self.next();
            let var = if self.is_sym("{") { None } else { Some(self.ident()?) };
            let handler = self.block()?;
            return Ok(Stmt::Try { body, var, handler });
        }
        if self.is_kw("return") {
            self.next();
            if self.peek().line != line || self.is_sym("}") || self.peek().kind == Kind::Eof {
                return Ok(Stmt::Return(None, line));
            }
            let e = self.expr(0)?;
            return Ok(Stmt::Return(Some(e), line));
        }
        if self.is_kw("break") { self.next(); return Ok(Stmt::Break(line)); }
        if self.is_kw("continue") { self.next(); return Ok(Stmt::Continue(line)); }
        // `++x` / `--x` como sentencia
        let prefix = if self.is_sym("++") { Some("+=") } else if self.is_sym("--") { Some("-=") } else { None };
        if prefix.is_some() { self.next(); }
        let e = self.expr(0)?;
        // `x++` / `x--` (en la misma línea): lo mismo que `x += 1` / `x -= 1`
        let step = prefix.or_else(|| {
            if self.peek().line != line { return None; }
            let op = if self.is_sym("++") { Some("+=") } else if self.is_sym("--") { Some("-=") } else { None };
            if op.is_some() { self.next(); }
            op
        });
        // `push(lista, x)` suelto modifica la lista: es `lista = push(lista, x)`
        if step.is_none() {
            if let EK::Call(g, args) = &e.k {
                if g == "push" && args.len() == 2 && matches!(args[0].k, EK::Var(_) | EK::Field(..) | EK::Index(..)) {
                    let target = args[0].clone();
                    return Ok(Stmt::Assign { target, op: "=".to_string(), value: e, line });
                }
            }
        }
        for op in ["=", "+=", "-=", "*=", "/=", "%="] {
            if step == Some(op) || (step.is_none() && self.is_sym(op)) {
                let value = if step.is_some() { Expr { k: EK::Int(1), line } } else { self.next(); self.expr(0)? };
                // Button1.Enabled = false  →  ui_set(Button1, "enabled", str(false))   (Enabled Visible Left Top Width Height BackColor ForeColor FontSize)
                if op == "=" {
                    if let EK::Field(b, prop) = &e.k { if matches!(&b.k, EK::Var(_)) && matches!(prop.as_str(), "Enabled" | "Visible" | "Left" | "Top" | "Width" | "Height" | "BackColor" | "ForeColor" | "FontSize") {
                        let sv = Expr { k: EK::Call("str".to_string(), vec![value]), line };
                        return Ok(Stmt::Expr(Expr { k: EK::Call("ui_set".to_string(), vec![(**b).clone(), Expr { k: EK::Str(prop.to_lowercase()), line }, sv]), line }));
                    } }
                }
                // Slider1.Value = 5 / Check1.Checked = true  →  ui_set(x, "value" | "checked", str(v))
                if let EK::Call(g, args) = &e.k {
                    let prop = match g.as_str() { "ui_value" => Some("value"), "ui_checked" => Some("checked"), _ => None };
                    if let (Some(prop), 1) = (prop, args.len()) {
                        let v = if op == "=" { value } else { Expr { k: EK::Bin(op[..1].to_string(), Box::new(e.clone()), Box::new(value)), line } };
                        let sv = Expr { k: EK::Call("str".to_string(), vec![v]), line };
                        return Ok(Stmt::Expr(Expr { k: EK::Call("ui_set".to_string(), vec![args[0].clone(), Expr { k: EK::Str(prop.to_string()), line }, sv]), line }));
                    }
                }
                // Label1.Caption = "x"  →  ui_set_text(Label1, "x")  (ya convertido a ui_get_text por la lectura de arriba)
                {
                    if let EK::Call(g, args) = &e.k { if g == "ui_get_text" && args.len() == 1 {
                        // Label1.Caption += "x"  →  ui_set_text(Label1, ui_get_text(Label1) + "x")
                        let v = if op == "=" { value } else { Expr { k: EK::Bin(op[..1].to_string(), Box::new(e.clone()), Box::new(value)), line } };
                        return Ok(Stmt::Expr(Expr { k: EK::Call("ui_set_text".to_string(), vec![args[0].clone(), v]), line }));
                    } }
                }
                return Ok(Stmt::Assign { target: e, op: op.to_string(), value, line });
            }
        }
        Ok(Stmt::Expr(e))
    }

    pub fn expr(&mut self, min: u8) -> R<Expr> {
        let mut l = self.unary()?;
        loop {
            let t = self.peek();
            if t.kind != Kind::Sym { break; }
            let p = match prec(&t.text) { Some(p) => p, None => break };
            if p < min { break; }
            let op = t.text.clone();
            let line = t.line;
            self.next();
            let r = self.expr(p + 1)?;
            l = Expr { k: EK::Bin(op, Box::new(l), Box::new(r)), line };
        }
        // pipe: `x | f`, `x | f(a, b)`, `x | modulo.f(a)` → f(x), f(x, a, b)... (el valor de la izquierda pasa a ser el primer argumento)
        if min == 0 {
            while self.is_sym("|") || self.is_sym("|>") {
                let line = self.next().line;
                let r = self.postfix()?;
                // `x | filter -> { _ > 3 }` (estilo Spork) = `x | filter(_ > 3)`
                if let EK::Var(n) = &r.k {
                    if self.is_sym("->") && self.at(1).kind == Kind::Sym && self.at(1).text == "{" {
                        self.next(); self.next();
                        let saved = self.no_struct; self.no_struct = false;
                        let body = self.expr(0)?;
                        self.no_struct = saved;
                        self.expect_sym("}")?;
                        l = Expr { k: EK::Call(n.clone(), vec![l, body]), line };
                        continue;
                    }
                }
                l = match r.k {
                    EK::Call(n, mut a) => { a.insert(0, l); Expr { k: EK::Call(n, a), line } }
                    EK::Var(n) => Expr { k: EK::Call(n, vec![l]), line },
                    EK::Field(b, f) if matches!(&b.k, EK::Var(_)) => match &b.k { EK::Var(m) => Expr { k: EK::Call(format!("{}.{}", m, f), vec![l]), line }, _ => unreachable!() },
                    _ => return Err(format!("línea {}: a la derecha de `|` debe ir una función (`x | f`, `x | f(a)`)", line)),
                };
            }
        }
        Ok(l)
    }

    fn unary(&mut self) -> R<Expr> {
        if self.is_sym("-") || self.is_sym("!") {
            let t = self.next();
            let e = self.unary()?;
            return Ok(Expr { k: EK::Un(t.text, Box::new(e)), line: t.line });
        }
        self.postfix()
    }

    fn args(&mut self, close: &str) -> R<Vec<Expr>> {
        let saved = self.no_struct;
        self.no_struct = false;
        let mut v = vec![];
        while !self.is_sym(close) {
            if self.peek().kind == Kind::Eof { return Err(self.err(&format!("falta '{}'", close))); }
            v.push(self.expr(0)?);
            if !self.eat_sym(",") && !self.is_sym(close) { return Err(self.err(&format!("se esperaba ',' o '{}'", close))); }
        }
        self.next();
        self.no_struct = saved;
        Ok(v)
    }

    fn postfix(&mut self) -> R<Expr> {
        let mut e = self.primary()?;
        loop {
            let same = self.peek().line == self.t[self.p.saturating_sub(1)].line;
            let line = e.line;
            if self.is_sym("(") && same {
                let name = match &e.k {
                    EK::Var(n) => n.clone(),
                    // modulo.funcion(...)
                    EK::Field(b, f) if matches!(&b.k, EK::Var(_)) => match &b.k { EK::Var(m) => format!("{}.{}", m, f), _ => unreachable!() },
                    // `lista[i].metodo(...)`, `a.b.metodo(...)`: llamada a un método
                    EK::Field(..) => String::new(),
                    _ => return Err(self.err("solo se pueden llamar funciones por nombre")),
                };
                self.next();
                let mut a = self.args(")")?;
                if name.is_empty() {
                    if let EK::Field(b, f) = e.k.clone() {
                        a.insert(0, *b);
                        e = Expr { k: EK::Call(method_name(&f), a), line };
                    }
                } else {
                    e = Expr { k: EK::Call(name, a), line };
                }
            } else if self.is_sym(".") {
                self.next();
                let f = self.ident()?;
                // Label1.Caption / TextBox1.Text / CheckBox1.Checked / Slider1.Value (lectura) → ui_get_text / ui_checked / ui_value
                let ui_get = match (&e.k, f.as_str()) { (EK::Var(_), "Caption") | (EK::Var(_), "Text") => Some("ui_get_text"), (EK::Var(_), "Checked") => Some("ui_checked"), (EK::Var(_), "Value") => Some("ui_value"), _ => None };
                e = match ui_get { Some(g) => Expr { k: EK::Call(g.to_string(), vec![e]), line }, None => Expr { k: EK::Field(Box::new(e), f), line } };
            } else if self.is_sym("[") && same {
                self.next();
                let saved = self.no_struct;
                self.no_struct = false;
                let i = self.expr(0)?;
                self.no_struct = saved;
                self.expect_sym("]")?;
                e = Expr { k: EK::Index(Box::new(e), Box::new(i)), line };
            } else { break; }
        }
        Ok(e)
    }

    /// `"hola #{nombre}!"` se convierte en `"hola " + str(nombre) + "!"`.
    fn interp(text: &str, line: usize) -> R<Expr> {
        let mut parts: Vec<Expr> = vec![];
        let mut lit = String::new();
        let mut it = text.chars();
        while let Some(ch) = it.next() {
            if ch != '\u{1}' { lit.push(ch); continue; }
            if !lit.is_empty() { parts.push(Expr { k: EK::Str(std::mem::take(&mut lit)), line }); }
            let mut src = String::new();
            for x in it.by_ref() { if x == '\u{2}' { break; } src.push(x); }
            let bad = |m: String| format!("línea {}: interpolación no válida: {}", line, m.splitn(2, ": ").nth(1).map(|s| s.to_string()).unwrap_or(m.clone()));
            let mut toks = lex(&src).map_err(bad)?;
            for t in toks.iter_mut() { t.line = line; }
            let mut sub = Parser::new(toks);
            let e = sub.expr(0).map_err(bad)?;
            if sub.peek().kind != Kind::Eof {
                return Err(format!("línea {}: interpolación no válida: sobra '{}' en #{{{}}}", line, sub.peek().text, src.trim()));
            }
            parts.push(Expr { k: EK::Call("str".into(), vec![e]), line });
        }
        if !lit.is_empty() { parts.push(Expr { k: EK::Str(lit), line }); }
        let mut it = parts.into_iter();
        let mut acc = it.next().unwrap_or(Expr { k: EK::Str(String::new()), line });
        for x in it { acc = Expr { k: EK::Bin("+".into(), Box::new(acc), Box::new(x)), line }; }
        Ok(acc)
    }

    fn primary(&mut self) -> R<Expr> {
        let t = self.peek().clone();
        let line = t.line;
        // `@campo` dentro de un método es `self.campo` (y `@metodo(...)` es `self.metodo(...)`)
        if t.kind == Kind::Sym && t.text == "@" && self.owner.is_some() && self.at(1).kind == Kind::Ident {
            self.next();
            let f = self.ident()?;
            return Ok(Expr { k: EK::Field(Box::new(Expr { k: EK::Var("self".to_string()), line }), f), line });
        }
        match t.kind {
            Kind::Int => {
                self.next();
                let v = t.text.parse::<i64>().map_err(|_| format!("línea {}: entero demasiado grande", line))?;
                Ok(Expr { k: EK::Int(v), line })
            }
            Kind::Float => { self.next(); Ok(Expr { k: EK::Float(t.text.parse().unwrap_or(0.0)), line }) }
            Kind::Str => { self.next(); Ok(Expr { k: EK::Str(t.text), line }) }
            Kind::IStr => { self.next(); Self::interp(&t.text, line) }
            Kind::Kw if t.text == "true" || t.text == "false" => {
                self.next();
                Ok(Expr { k: EK::Bool(t.text == "true"), line })
            }
            // función anónima: fn(float x) -> float { ... }  o  fn(float x) -> float => x * x
            // se eleva a una función normal `lambda$N` (sin capturas) y la expresión es su nombre
            Kind::Kw if t.text == "func" && self.at(1).kind == Kind::Sym && self.at(1).text == "(" => {
                self.next();
                self.next();
                let mut params = vec![];
                while !self.is_sym(")") {
                    if self.peek().kind == Kind::Eof { return Err(self.err("parámetros sin cerrar")); }
                    let ty = self.ty()?;
                    let n = self.ident()?;
                    self.eat_sym(",");
                    params.push((n, ty));
                }
                self.next();
                let ret = if self.eat_sym("->") { self.ty()? } else { Type::Void };
                let body = if self.eat_sym("=>") {
                    let l = self.peek().line;
                    let e = self.expr(0)?;
                    if ret == Type::Void { vec![Stmt::Expr(e)] } else { vec![Stmt::Return(Some(e), l)] }
                } else { self.block()? };
                self.nlam += 1;
                let name = format!("lambda${}", self.nlam);
                self.lifted.push(FuncDef { name: name.clone(), params, ret, body, memo: false, refs: vec![], fast: false, native: None, accel: None, line });
                Ok(Expr { k: EK::Var(name), line })
            }
            Kind::Ident => {
                self.next();
                let mut tname = t.text.clone();
                if self.is_sym(".") && self.at(1).kind == Kind::Ident && self.at(2).kind == Kind::Sym && self.at(2).text == "{"
                    && self.at(1).text.chars().next().map_or(false, |c| c.is_uppercase()) && !self.no_struct {
                    self.next();
                    tname = format!("{}.{}", tname, self.ident()?);
                }
                let upper = tname.rsplit('.').next().and_then(|n| n.chars().next()).map_or(false, |c| c.is_uppercase());
                if upper && self.is_sym("{") && !self.no_struct {
                    self.next();
                    let saved = self.no_struct;
                    self.no_struct = false;
                    let mut fields = vec![];
                    while !self.is_sym("}") {
                        if self.peek().kind == Kind::Eof { return Err(self.err("falta '}'")); }
                        let n = self.ident()?;
                        self.expect_sym(":")?;
                        let v = self.expr(0)?;
                        self.eat_sym(",");
                        fields.push((n, v));
                    }
                    self.next();
                    self.no_struct = saved;
                    return Ok(Expr { k: EK::Lit(tname, fields), line });
                }
                Ok(Expr { k: EK::Var(t.text), line })
            }
            Kind::Sym if t.text == "(" => {
                self.next();
                let saved = self.no_struct;
                self.no_struct = false;
                let e = self.expr(0)?;
                self.no_struct = saved;
                self.expect_sym(")")?;
                Ok(e)
            }
            Kind::Sym if t.text == "[" => {
                self.next();
                let v = self.args("]")?;
                Ok(Expr { k: EK::Arr(v), line })
            }
            Kind::Sym if t.text == "{" => {
                self.next();
                let saved = self.no_struct;
                self.no_struct = false;
                let mut v = vec![];
                while !self.is_sym("}") {
                    if self.peek().kind == Kind::Eof { return Err(self.err("falta '}' en el diccionario")); }
                    let k = self.expr(0)?;
                    self.expect_sym(":")?;
                    let x = self.expr(0)?;
                    v.push((k, x));
                    if !self.eat_sym(",") && !self.is_sym("}") { return Err(self.err("se esperaba ',' o '}'")); }
                }
                self.next();
                self.no_struct = saved;
                Ok(Expr { k: EK::Dict(v), line })
            }
            _ => Err(self.err("expresión no válida")),
        }
    }
}

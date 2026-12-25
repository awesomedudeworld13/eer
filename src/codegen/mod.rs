//! Turns the checked program into C, which clang or gcc then optimises and assembles.

mod func;
mod names;

use crate::check::Program;
use crate::ir::{self, Const, FuncId, GlobalId, Linkage, Uses};
use crate::source::{SourceMap, Span};
use crate::types::{Ty, TyKind};
use func::FnGen;
use std::collections::{HashMap, HashSet};
use std::fmt::Write;
use std::rc::Rc;

pub(crate) struct Gen<'a> {
    pub program: &'a Program,
    pub sources: &'a SourceMap,
    strings: HashMap<Rc<str>, usize>,
    /// Constant data: string literals.
    data: String,
}

/// Generates one C file for the whole program.
pub fn generate(program: &Program, sources: &SourceMap) -> String {
    let mut g = Gen { program, sources, strings: HashMap::new(), data: String::new() };
    let live = g.reachable();
    let mut code = String::new();
    for &id in &live {
        let f = &program.funcs[id.0 as usize];
        if let Some(body) = &f.body {
            let header = g.header(id, Some(body));
            let text = FnGen::new(&mut g, &body.locals).function(body, f.ret);
            let _ = write!(code, "\n{header} {{\n{text}}}\n");
        }
    }
    let start = g.start_function();

    let mut out = String::from("#include \"eer_rt.h\"\n\n");
    for (i, global) in program.globals.iter().enumerate() {
        let id = GlobalId(i as u32);
        let ty = g.cty(global.ty);
        let _ = write!(out, "static {ty} {}", g.global_name(id));
        // Constants are there before the program starts; everything else is set by `eer_start`.
        if let Some(c) = global.init.as_ref().and_then(|e| e.as_const()) {
            if !matches!(c, Const::Str(_)) {
                let _ = write!(out, " = {}", g.constant(c, global.ty));
            }
        }
        out.push_str(";\n");
    }
    for &id in &live {
        if !matches!(program.funcs[id.0 as usize].linkage, Linkage::Runtime(_)) {
            let header = g.header(id, None);
            let _ = writeln!(out, "{header};");
        }
    }
    out.push('\n');
    out.push_str(&g.data);
    out.push_str(&code);
    out.push_str(&start);
    out
}

impl<'a> Gen<'a> {
    // ----- which functions are used -----

    fn reachable(&self) -> Vec<FuncId> {
        let mut seen = HashSet::new();
        let mut todo = vec![self.program.main];
        for g in &self.program.globals {
            if let Some(init) = &g.init {
                todo.extend(Uses::of_expr(init).funcs);
            }
        }
        while let Some(f) = todo.pop() {
            if !seen.insert(f) {
                continue;
            }
            if let Some(body) = &self.program.funcs[f.0 as usize].body {
                todo.extend(Uses::of_stmts(&body.code).funcs);
            }
        }
        let mut live: Vec<FuncId> = seen.into_iter().collect();
        live.sort();
        live
    }

    // ----- declarations -----

    /// The C declaration of a function. With a body, its parameters get names.
    fn header(&self, id: FuncId, body: Option<&ir::Body>) -> String {
        let f = &self.program.funcs[id.0 as usize];
        let name = self.func_name(id);
        let mut params: Vec<String> = Vec::new();
        for (i, ty) in f.params.iter().enumerate() {
            let mut p = self.cty(*ty);
            if let Some(body) = body {
                let local = body.params[i];
                let _ = write!(p, " {}", names::local(&body.locals[local.0 as usize], local));
            }
            params.push(p);
        }
        if f.c_variadic {
            params.push("...".into());
        } else if params.is_empty() {
            params.push("void".into());
        }
        let ret = self.cty(f.ret);
        let params = params.join(", ");
        match &f.linkage {
            Linkage::Eer => {
                let inline = if f.inline { "static inline " } else { "static " };
                format!("{inline}{ret} {name}({params})")
            }
            Linkage::Runtime(_) => String::new(),
            // The label ties our name to the real symbol, so it cannot clash with a header.
            Linkage::C(symbol) => {
                format!("extern {ret} {name}({params}) __asm__(EER_SYMBOL \"{symbol}\")")
            }
        }
    }

    pub(crate) fn func_name(&self, id: FuncId) -> String {
        let f = &self.program.funcs[id.0 as usize];
        match &f.linkage {
            Linkage::Runtime(name) => name.clone(),
            _ => format!("f{}_{}", id.0, names::sanitize(&f.name)),
        }
    }

    pub(crate) fn global_name(&self, id: GlobalId) -> String {
        format!("g{}_{}", id.0, names::sanitize(&self.program.globals[id.0 as usize].name))
    }

    /// The C type that holds a value of type `t`.
    pub(crate) fn cty(&self, t: Ty) -> String {
        let name = match t {
            Ty::VOID => "void",
            Ty::BOOL => "bool",
            Ty::CHAR | Ty::UINT => "u32",
            Ty::BYTE => "i8",
            Ty::SHORT => "i16",
            Ty::INT => "i32",
            Ty::LONG => "i64",
            Ty::UBYTE => "u8",
            Ty::USHORT => "u16",
            Ty::ULONG => "u64",
            Ty::FLOAT => "f32",
            Ty::DOUBLE => "f64",
            Ty::STRING => "EerString*",
            _ => match self.program.types.kind(t) {
                TyKind::Ptr(to, volatile) => {
                    let volatile = if *volatile { "volatile " } else { "" };
                    return format!("{volatile}{}*", self.cty(*to));
                }
                _ => "void*",
            },
        };
        name.into()
    }

    // ----- constants -----

    pub(crate) fn constant(&mut self, c: &Const, ty: Ty) -> String {
        match c {
            Const::Bool(b) => b.to_string(),
            Const::Null => "NULL".into(),
            Const::Str(s) => self.literal(s),
            Const::Float(v) => names::float(*v, ty == Ty::FLOAT),
            Const::Int(v) => match ty {
                Ty::DOUBLE | Ty::FLOAT => names::float(*v as f64, ty == Ty::FLOAT),
                _ => names::int(*v, ty),
            },
        }
    }

    /// A string constant, stored once in the program however often it is used.
    pub(crate) fn literal(&mut self, s: &Rc<str>) -> String {
        let next = self.strings.len();
        let n = *self.strings.entry(s.clone()).or_insert(next);
        if n == next {
            let length = s.chars().count();
            let _ = writeln!(
                self.data,
                "static EerString s{n} = EER_LITERAL({length}, {}, {}, {});",
                s.len(),
                names::java_hash(s),
                names::c_string(s.as_bytes())
            );
        }
        format!("(&s{n})")
    }

    // ----- start of the program -----

    /// `eer_start` sets the global variables and calls `main`.
    fn start_function(&mut self) -> String {
        let program = self.program;
        let mut out = String::from("\ni32 eer_start(void) {\n");
        for id in init_order(program) {
            let global = &program.globals[id.0 as usize];
            let Some(init) = &global.init else { continue };
            if init.as_const().is_some_and(|c| !matches!(c, Const::Str(_))) {
                continue;
            }
            let name = self.global_name(id);
            let text = FnGen::new(self, &global.init_locals).initializer(&name, init);
            let _ = write!(out, "    {{\n{text}    }}\n");
        }
        let main = self.func_name(program.main);
        if program.funcs[program.main.0 as usize].ret == Ty::INT {
            let _ = writeln!(out, "    return {main}();");
        } else {
            let _ = writeln!(out, "    {main}();\n    return 0;");
        }
        out.push_str("}\n");
        out
    }

    /// A `#line` directive, so that debuggers and stack traces show the Eer source.
    pub(crate) fn position(&self, span: Span) -> (usize, &'a str) {
        (self.sources.line_of(span), &self.sources.file(span.file).name)
    }
}

/// Sorts global variables so that each is set before the ones whose values use it, whether they
/// use it directly or through functions they call.
fn init_order(program: &Program) -> Vec<GlobalId> {
    struct Walk<'p> {
        program: &'p Program,
        done: HashSet<GlobalId>,
        funcs: HashSet<FuncId>,
        order: Vec<GlobalId>,
    }
    impl Walk<'_> {
        fn global(&mut self, id: GlobalId) {
            if !self.done.insert(id) {
                return;
            }
            if let Some(init) = &self.program.globals[id.0 as usize].init {
                self.uses(Uses::of_expr(init));
            }
            self.order.push(id);
        }
        fn uses(&mut self, uses: Uses) {
            for g in uses.globals {
                self.global(g);
            }
            for f in uses.funcs {
                if self.funcs.insert(f) {
                    if let Some(body) = &self.program.funcs[f.0 as usize].body {
                        self.uses(Uses::of_stmts(&body.code));
                    }
                }
            }
        }
    }
    let mut w =
        Walk { program, done: HashSet::new(), funcs: HashSet::new(), order: Vec::new() };
    for i in 0..program.globals.len() {
        w.funcs.clear();
        w.global(GlobalId(i as u32));
    }
    w.order
}

/// True if using the value twice costs nothing and needs no parentheses.
pub(crate) fn is_atom(c: &str) -> bool {
    c.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.')
}


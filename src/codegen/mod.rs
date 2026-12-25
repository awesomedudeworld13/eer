//! Turns the checked program into C, which clang or gcc then optimises and assembles.

mod classes;
mod func;
mod inits;
mod live;
mod names;
mod tries;
mod values;

use crate::check::{Class, Program};
use crate::ir::{self, Const, FuncId, GlobalId, Linkage};
use crate::source::{SourceMap, Span};
use crate::types::{ClassId, Ty, TyKind};
use func::FnGen;
use inits::Inits;
use live::Live;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write;
use std::rc::Rc;

pub(crate) struct Gen<'a> {
    pub program: &'a Program,
    pub sources: &'a SourceMap,
    pub live: Live,
    pub inits: Inits,
    /// The class of each lambda, by its function.
    pub lambda_classes: HashMap<FuncId, ClassId>,
    /// Objects of lambdas that hold no variables.
    singletons: BTreeSet<ClassId>,
    strings: HashMap<Rc<str>, usize>,
    /// Constant data: string literals and the contents of arrays.
    data: String,
    tables: usize,
    /// The types of variables that lambdas share with the function around them, by the name
    /// that they have in C.
    cells: RefCell<BTreeMap<String, Ty>>,
    /// Types that need a definition in C.
    values: RefCell<BTreeSet<Ty>>,
    /// Methods of structs that are called on objects.
    unboxing: RefCell<BTreeSet<FuncId>>,
    /// The types of what pointers point at, if memory is used as several types.
    aliases: RefCell<BTreeMap<String, Ty>>,
}

/// Generates one C file for the whole program.
pub fn generate(program: &Program, sources: &SourceMap) -> String {
    let classes = program.classes.iter().enumerate();
    let lambda_classes =
        classes.filter_map(|(i, c)| Some((c.lambda?, ClassId(i as u32)))).collect();
    let live = Live::find(program);
    let mut g = Gen {
        inits: Inits::new(program, &live),
        program,
        sources,
        live,
        lambda_classes,
        singletons: BTreeSet::new(),
        strings: HashMap::new(),
        data: String::new(),
        tables: 0,
        cells: RefCell::default(),
        values: RefCell::default(),
        unboxing: RefCell::default(),
        aliases: RefCell::default(),
    };

    let mut code = String::new();
    for id in g.live.funcs.clone() {
        let f = &program.funcs[id.0 as usize];
        if let Some(body) = &f.body {
            let header = g.header(id, Some(body));
            let text = FnGen::new(&mut g, id, body).function();
            let _ = write!(code, "\n{header} {{\n{text}}}\n");
        }
    }
    let start = g.start_function();
    let globals = g.globals();
    let mut descriptors = String::new();
    g.descriptors(&mut descriptors);

    let mut rest = String::new();
    for id in g.live.funcs.clone() {
        if !matches!(program.funcs[id.0 as usize].linkage, Linkage::Runtime(_)) {
            let _ = writeln!(rest, "{};", g.header(id, None));
        }
    }
    g.unboxing_methods(&mut rest);
    rest.push('\n');
    rest.push_str(&descriptors);
    for &c in &g.singletons {
        let (s, d) = (g.struct_name(c), g.descriptor(g.class(c).ty));
        let _ = writeln!(rest, "static struct {s} L{} = {{&{d}}};", c.0);
    }
    rest.push_str(&g.data);
    rest.push_str(&globals);
    g.lazy_inits(&mut rest);
    rest.push_str(&code);
    rest.push_str(&start);

    // Everything else says which types it needs, so these are written last.
    let mut structs = String::new();
    g.structs(&mut structs);
    let mut out = String::from("#include \"eer_rt.h\"\n\n");
    g.value_types(&mut out);
    out + &structs + &rest
}

impl<'a> Gen<'a> {
    pub(crate) fn class(&self, c: ClassId) -> &'a Class {
        &self.program.classes[c.0 as usize]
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
                let l = &body.locals[local.0 as usize];
                // A shared variable is somewhere else; the parameter only brings its first value.
                let first = if self.is_shared(l) { "p" } else { "v" };
                let _ = write!(p, " {first}{}", &names::local(l, local)[1..]);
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
                let inline = if f.inline { "EER_INLINE" } else { "static" };
                format!("{inline} {ret} {name}({params})")
            }
            Linkage::Exported(_) => format!("{ret} {name}({params})"),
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
            Linkage::Runtime(name) | Linkage::Exported(name) => name.clone(),
            _ => format!("f{}_{}", id.0, names::sanitize(&f.name)),
        }
    }

    /// Global variables. The ones with references are kept together, because the collector has
    /// to look at them.
    fn globals(&mut self) -> String {
        let mut out = String::new();
        let mut refs = String::new();
        let mut values = String::new();
        for id in self.live.globals.clone() {
            let global = &self.program.globals[id.0 as usize];
            let ty = self.cty(global.ty);
            let name = format!("g{}_{}", id.0, names::sanitize(&global.name));
            if self.has_refs(global.ty) {
                let _ = writeln!(refs, "    {ty} {name};");
                if let Some(c) = &global.value {
                    let _ = write!(values, ".{name} = {}, ", self.constant(c, global.ty));
                }
                continue;
            }
            let _ = write!(out, "static {ty} {name}");
            // Constants are there before the program starts.
            if let Some(c) = &global.value {
                let _ = write!(out, " = {}", self.constant(c, global.ty));
            }
            out.push_str(";\n");
        }
        if !refs.is_empty() {
            let values = values.trim_end_matches(", ");
            let values = if values.is_empty() { String::new() } else { format!(" = {{{values}}}") };
            let _ = write!(out, "static struct {{\n{refs}}} G{values};\n");
        }
        out
    }

    pub(crate) fn global_name(&self, id: GlobalId) -> String {
        let global = &self.program.globals[id.0 as usize];
        let group = if self.has_refs(global.ty) { "G." } else { "" };
        format!("{group}g{}_{}", id.0, names::sanitize(&global.name))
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
                    return format!("{}{}*", self.cty(*to), if *volatile { " volatile" } else { "" });
                }
                TyKind::Boxed(p) if p.is_prim() => return format!("{}n", self.cty(*p)),
                TyKind::Boxed(_) | TyKind::Struct(_) => return self.value_type(t),
                _ => "void*",
            },
        };
        name.into()
    }

    /// True for a variable that lives on the heap, because lambdas change it or see it change.
    pub(crate) fn is_shared(&self, l: &ir::Local) -> bool {
        l.cell.is_some_and(|c| self.program.cells[c.0 as usize].mutated)
    }

    /// The struct for a shared variable of this type: `Cell_i32`.
    pub(crate) fn cell(&self, ty: Ty) -> String {
        let name = self.elem_name(ty);
        self.cells.borrow_mut().insert(name.clone(), ty);
        format!("Cell_{name}")
    }

    /// The only object of a lambda that holds nothing.
    pub(crate) fn singleton(&mut self, c: ClassId) -> String {
        self.singletons.insert(c);
        format!("((void*) &L{})", c.0)
    }

    /// The name for elements of arrays, which the runtime uses in the names of its macros.
    pub(crate) fn elem_name(&self, ty: Ty) -> String {
        match self.program.types.is_ptr(ty) {
            true => self.value_type(ty),
            false if self.program.types.is_ref(ty) => "ref".into(),
            false => self.cty(ty),
        }
    }

    // ----- constants -----

    pub(crate) fn constant(&mut self, c: &Const, ty: Ty) -> String {
        match c {
            Const::Bool(b) => b.to_string(),
            Const::Null => match self.program.types.unboxed(ty) {
                Some(_) => format!("(({}) {{0}})", self.cty(ty)),
                None => "NULL".into(),
            },
            Const::Str(s) => self.literal(s),
            Const::Float(v) => names::float(*v, ty == Ty::FLOAT),
            Const::Int(v) => match ty {
                Ty::DOUBLE | Ty::FLOAT => names::float(*v as f64, ty == Ty::FLOAT),
                _ if self.program.types.is_ptr(ty) => format!("(({}) {:#x})", self.cty(ty), *v as u64),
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

    /// Constant numbers that fill a new array.
    pub(crate) fn table(&mut self, elem: Ty, values: &[String]) -> String {
        self.tables += 1;
        let name = format!("k{}", self.tables);
        let _ = write!(self.data, "static const {} {name}[] = {{", self.cty(elem));
        for (i, v) in values.iter().enumerate() {
            let space = if i % 16 == 0 { "\n    " } else { " " };
            let _ = write!(self.data, "{space}{v},");
        }
        self.data.push_str("\n};\n");
        name
    }

    // ----- start of the program -----

    /// `eer_start` sets the global variables and calls `main`.
    fn start_function(&mut self) -> String {
        let main = &self.program.funcs[self.program.main.0 as usize];
        let mut out = String::from("\ni32 eer_start(i32 count, char **args) {\n");
        if self.live.globals.iter().any(|g| self.has_refs(self.program.globals[g.0 as usize].ty)) {
            out.push_str("    eer_gc_add_roots(&G, &G + 1);\n");
        }
        for init in &self.inits.at_start {
            let f = self.program.inits[init.0 as usize].func;
            let _ = writeln!(out, "    {}();", self.func_name(f));
        }
        if let Some(init) = main.class_init.filter(|i| self.inits.lazy.contains(i)) {
            let _ = writeln!(out, "    init_{}();", init.0);
        }
        let name = self.func_name(self.program.main);
        let args = match main.params.first() {
            Some(ty) => format!("eer_program_args(&{}, count, args)", self.descriptor(*ty)),
            None => String::new(),
        };
        if main.ret == Ty::INT {
            let _ = writeln!(out, "    return {name}({args});");
        } else {
            let _ = writeln!(out, "    {name}({args});\n    return 0;");
        }
        out.push_str("}\n");
        out
    }

    /// Classes whose static fields are set on first use, because that has visible effects.
    fn lazy_inits(&self, out: &mut String) {
        for id in &self.inits.lazy {
            let init = &self.program.inits[id.0 as usize];
            let _ = writeln!(out, "static bool ready_{};", id.0);
            let _ = writeln!(out, "static EER_COLD void init_{}(void) {{", id.0);
            let _ = writeln!(out, "    if (ready_{0}) return;\n    ready_{0} = true;", id.0);
            if let Some(parent) = init.parent.filter(|p| self.inits.lazy.contains(p)) {
                let _ = writeln!(out, "    init_{}();", parent.0);
            }
            let _ = writeln!(out, "    {}();\n}}", self.func_name(init.func));
        }
    }

    /// A `#line` directive, so that debuggers and stack traces show the Eer source.
    pub(crate) fn position(&self, span: Span) -> (usize, &'a str) {
        (self.sources.line_of(span), &self.sources.file(span.file).name)
    }

}

/// True if using the value twice costs nothing and needs no parentheses.
pub(crate) fn is_atom(c: &str) -> bool {
    c.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.')
}

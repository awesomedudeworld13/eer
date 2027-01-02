//! Turns the checked program into C, which clang or gcc then optimises and assembles.

mod classes;
pub mod debug;
mod escape;
mod fast_loops;
mod func;
mod inits;
mod live;
mod names;
mod parts;
mod tries;
mod values;

use crate::check::{Class, Program};
use crate::ir::{self, Const, FuncId, GlobalId, Linkage};
use crate::source::SourceMap;
use crate::types::{ClassId, Ty, TyKind};
use escape::OnStack;
use func::FnGen;
use inits::Inits;
use live::Live;
use parts::{Function, Parts};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write;
use std::rc::Rc;

pub(crate) struct Gen<'a> {
    pub program: &'a Program,
    pub sources: &'a SourceMap,
    pub live: Live,
    pub inits: Inits,
    /// Objects that can be on the stack.
    on_stack: OnStack,
    /// The class of each lambda, by its function.
    pub lambda_classes: HashMap<FuncId, ClassId>,
    /// Objects of lambdas that hold no variables.
    singletons: BTreeSet<ClassId>,
    /// The types of arrays without elements. There is one of each.
    empty_arrays: BTreeSet<Ty>,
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
    /// Types with a `string` in them that the program copies.
    copied: RefCell<BTreeSet<Ty>>,
    /// The types of what pointers point at, if memory is used as several types.
    aliases: RefCell<BTreeMap<String, Ty>>,
    /// For the debugger.
    debug: bool,
    /// The types that it has to know.
    shapes: RefCell<BTreeSet<Ty>>,
}

/// Generates one C file for the whole program.
pub fn generate(program: &Program, sources: &SourceMap, debug: bool) -> String {
    let classes = program.classes.iter().enumerate();
    let lambda_classes =
        classes.filter_map(|(i, c)| Some((c.lambda?, ClassId(i as u32)))).collect();
    let live = Live::find(program);
    let mut g = Gen {
        inits: Inits::new(program, &live),
        // The debugger may show objects for longer than the program needs them.
        on_stack: if debug { OnStack::default() } else { escape::find(program, &live) },
        program,
        sources,
        live,
        lambda_classes,
        singletons: BTreeSet::new(),
        empty_arrays: BTreeSet::new(),
        strings: HashMap::new(),
        data: String::new(),
        tables: 0,
        cells: RefCell::default(),
        values: RefCell::default(),
        unboxing: RefCell::default(),
        copied: RefCell::default(),
        aliases: RefCell::default(),
        debug,
        shapes: RefCell::default(),
    };

    let mut functions = Vec::new();
    for id in g.live.funcs.clone() {
        let f = &program.funcs[id.0 as usize];
        if let Some(body) = &f.body {
            let header = g.header(id, Some(body));
            let code = format!("\n{}", FnGen::new(&mut g, id, body).function(&header));
            let group = f.name.split(['.', '<']).next().unwrap_or("").to_string();
            let exported = matches!(f.linkage, Linkage::Exported(_));
            functions.push(Function { id: id.0, group, exported, inline: f.inline, code });
            if g.on_stack.makers.contains(&id) {
                let header = g.maker_header(id, Some(body));
                let code = format!("\n{}", FnGen::new(&mut g, id, body).maker().function(&header));
                // Every part of the program has its own, under a number that is no other's.
                functions.push(Function { id: u32::MAX, group: String::new(), exported: false, inline: true, code });
            }
        }
    }
    let start = g.start_function();
    let globals = g.globals();
    let mut descriptors = String::new();
    g.descriptors(&mut descriptors);
    let mut unboxing = String::new();
    g.unboxing_methods(&mut unboxing);
    let mut data = descriptors;
    for &c in &g.singletons {
        let (s, d) = (g.struct_name(c), g.descriptor(g.class(c).ty));
        let _ = writeln!(data, "static struct {s} L{} = {{&{d}}};", c.0);
    }
    for &ty in &g.empty_arrays {
        let _ = writeln!(data, "static EerArray E{} = {{&{}}};", ty.0, g.descriptor(ty));
    }
    data.push_str(&g.data);
    data.push_str(&globals);
    for id in &g.inits.lazy {
        let _ = writeln!(data, "static EerClassState class_{};", id.0);
    }
    let mut inits = String::new();
    g.lazy_inits(&mut inits);
    let mut names = String::new();
    g.function_names(&mut names);
    let mut shapes = String::new();
    if debug {
        names.push_str(&g.global_table());
        // Descriptions of objects lead to their shapes, and those to types.
        data = g.object_shapes() + &data;
        shapes = g.shapes();
    }

    let count = parts::count(functions.iter().map(|f| f.code.len()).sum());
    let parts = (count > 1).then(|| Parts::new(&functions, &[&data, &unboxing, &inits, &start], count));
    let mut rest = String::new();
    g.copy_functions(&mut rest);
    for id in g.live.funcs.clone() {
        if !matches!(program.funcs[id.0 as usize].linkage, Linkage::Runtime(_)) {
            let declaration = g.header(id, None);
            let declaration = parts.as_ref().map(|p| p.linkage(id.0, &declaration)).unwrap_or(declaration);
            let _ = writeln!(rest, "{declaration};");
            if g.on_stack.makers.contains(&id) {
                let _ = writeln!(rest, "{};", g.maker_header(id, None));
            }
        }
    }
    rest.push_str(&unboxing);
    rest.push('\n');
    match &parts {
        None => {
            rest.push_str(&shapes);
            rest.extend([data, inits]);
            rest.extend(functions.into_iter().map(|f| f.code));
            rest.extend([start, names]);
        }
        Some(parts) => {
            rest.extend([parts::data(&shapes), parts::data(&data), inits, parts.code(&functions)]);
            rest.push_str(&parts::only_first(&(start + &names)));
        }
    }

    // Everything else says which types it needs, so these are written last.
    let mut structs = String::new();
    g.structs(&mut structs);
    let mut out = String::new();
    if count > 1 {
        let _ = writeln!(out, "// parts: {count}");
    }
    for library in &program.libraries {
        let _ = writeln!(out, "// library: {library}");
    }
    out.push_str("#include \"eer_rt.h\"\n\n");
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
                // C compilers refuse to inline what uses `setjmp`.
                let inline = if f.inline && !f.body.as_ref().is_some_and(has_try) { "EER_INLINE" } else { "static" };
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

    /// The same for the version of a function that gets a place for the object that it returns.
    fn maker_header(&self, id: FuncId, body: Option<&ir::Body>) -> String {
        let header = self.header(id, body);
        let (_, params) = header.split_once(&format!("{}(", self.func_name(id))).expect("it has a name");
        let inline = if self.program.funcs[id.0 as usize].inline { "EER_INLINE" } else { "static" };
        format!("{inline} void* {}(void* into, {params}", self.maker_name(id))
    }

    pub(crate) fn maker_name(&self, id: FuncId) -> String {
        format!("into_{}", self.func_name(id))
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
            let volatile = if global.is_volatile { " volatile" } else { "" };
            let ty = format!("{}{volatile}", self.cty(global.ty));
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
            let _ = write!(out, "struct Globals {{\n{refs}}};\nstatic struct Globals G{values};\n");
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
                TyKind::Boxed(_) | TyKind::Struct(_) | TyKind::Fixed(..) => return self.value_type(t),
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
                None if !self.program.types.is_struct(ty) && self.program.types.fixed(ty).is_none() => "NULL".into(),
                _ => format!("(({}) {{0}})", self.cty(ty)),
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

    pub(crate) fn empty_array(&mut self, ty: Ty) -> String {
        self.empty_arrays.insert(ty);
        format!("((void*) &E{})", ty.0)
    }

    /// A string constant, stored once in the program however often it is used.
    pub(crate) fn literal(&mut self, s: &Rc<str>) -> String {
        let next = self.strings.len();
        let n = *self.strings.entry(s.clone()).or_insert(next);
        if n == next {
            let length = s.chars().count();
            let mut bytes = s.as_bytes().to_vec();
            if length != s.len() {
                bytes.resize(s.len() + 24 + s.len() / 16, 0); // EER_MARK_SIZE and a table
            }
            let _ = writeln!(
                self.data,
                "static EerString s{n} = EER_LITERAL({length}, {}, {}, {});",
                s.len(),
                names::java_hash(s),
                names::c_string(&bytes)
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
        // Nothing after this comes from an Eer file.
        let mut out = String::from("\n#line 1 \"start.c\"\ni32 eer_start(i32 count, char **args) {\n");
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
            let _ = writeln!(out, "static EER_COLD void init_{}(void) {{", id.0);
            let _ = writeln!(out, "    if (!eer_class_begin(&class_{})) return;", id.0);
            if let Some(parent) = init.parent.filter(|p| self.inits.lazy.contains(p)) {
                let _ = writeln!(out, "    init_{}();", parent.0);
            }
            // Even if something is thrown, other threads must not wait forever.
            let _ = writeln!(
                out,
                "    EerTry t;\n    eer_begin_try(&t);\n    if (!eer_save_registers(t.registers)) {{\n        \
                 {}();\n        eer_end_try(&t);\n        eer_class_end(&class_{1});\n    }} else {{\n        \
                 eer_class_end(&class_{1});\n        eer_throw(t.exception);\n    }}\n}}",
                self.func_name(init.func),
                id.0
            );
        }
    }

    /// A text with the name of each function, for stack traces. The sign between the number and
    /// the name says how to show it; see `throw.c`.
    fn function_names(&self, out: &mut String) {
        out.push_str("const char eer_function_names[] =");
        let throwable = self.program.classes.iter().position(|c| c.name == "Throwable");
        let fields: BTreeSet<FuncId> =
            self.program.classes.iter().filter_map(|c| c.field_init.flatten()).collect();
        for &id in &self.live.funcs {
            let f = &self.program.funcs[id.0 as usize];
            if f.linkage != Linkage::Eer {
                continue;
            }
            let makes_exception = f.name.ends_with(".new") && {
                let mut class = f.params.first().and_then(|t| self.program.types.class_of(*t));
                while class.is_some_and(|c| Some(c.0 as usize) != throwable) {
                    class = self.class(class.unwrap()).parent;
                }
                class.is_some()
            };
            let sign = match () {
                _ if makes_exception || matches!(f.name.as_str(), "Throwable.fillInStackTrace" | "Globals.$exception") => '!',
                _ if fields.contains(&id) => '~',
                _ if f.is_std => '+',
                _ => ' ',
            };
            let _ = write!(out, "\n    {}", names::c_string(format!("{}{sign}{}\n", id.0, f.name).as_bytes()));
        }
        out.push_str("\n    \"\";\n");
    }
}

/// True if using the value twice costs nothing and needs no parentheses.
pub(crate) fn is_atom(c: &str) -> bool {
    c.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.')
}

fn has_try(body: &crate::ir::Body) -> bool {
    let mut found = false;
    crate::ir::walk(&body.code, &mut |n| {
        found |= matches!(n, crate::ir::Node::Stmt(s) if matches!(s.kind, crate::ir::StmtKind::Try { .. }));
    });
    found
}

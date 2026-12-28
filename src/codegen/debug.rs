//! What programs carry with them for the debugger, only with `eer debug`.
//!
//! Every function of the program keeps an `EerFrame` with the addresses of its variables, and calls
//! `eer_step` before each statement. Tables tell the runtime, which talks to the editor, where the
//! statements are, which variables exist there, and what values and objects consist of.

use super::classes::Member;
use super::func::FnGen;
use super::{names, Gen};
use crate::check::Program;
use crate::ir::*;
use crate::source::Span;
use crate::types::{ClassId, Ty, TyKind};
use std::collections::{BTreeSet, HashSet};
use std::fmt::Write;

/// A place at which the program can stop.
struct Step {
    line: usize,
    column: usize,
}

/// A variable, and the steps at which it exists.
struct Shown {
    id: LocalId,
    first: usize,
    last: Option<usize>,
}

#[derive(Default)]
pub(super) struct Steps {
    all: Vec<Step>,
    /// The variables so far. Those without a last step exist now.
    shown: Vec<Shown>,
}

/// Prepares a program for the debugger: variables stay in memory for the whole function.
pub fn prepare(program: &mut Program) {
    for f in program.funcs.iter_mut().filter(|f| !f.is_std) {
        let Some(body) = &mut f.body else { continue };
        let mut own: HashSet<LocalId> = body.params.iter().copied().collect();
        own.extend(body.captures.iter().map(|c| c.local));
        walk(&body.code, &mut |n| {
            if let Node::Stmt(Stmt { kind: StmtKind::Try(t), .. }) = n {
                own.insert(t.exception);
            }
        });
        for (i, l) in body.locals.iter_mut().enumerate() {
            l.hoisted |= !own.contains(&LocalId(i as u32));
        }
    }
}

/// Leaves out what only the debugger calls.
pub fn leave_out(program: &mut Program) {
    let funcs = &program.funcs;
    program.exported.retain(|f| {
        !matches!(&funcs[f.0 as usize].linkage, Linkage::Exported(name) if name.starts_with("eer_debug_"))
    });
}

impl FnGen<'_, '_> {
    /// Whether the debugger can stop in this function.
    pub(super) fn has_steps(&self) -> bool {
        self.g.debug && !self.func.is_std
    }

    /// The program can stop here, before the statement at `span`.
    pub(super) fn step(&mut self, span: Span) {
        // Methods that nobody wrote, such as `toString` of a record, stand for the whole class.
        if !self.has_steps() || span == self.func.span || self.g.sources.is_std(span) {
            return;
        }
        let (line, column) = self.g.sources.file(span.file).line_col(span.lo);
        let n = self.steps.all.len();
        self.steps.all.push(Step { line, column });
        self.at = span;
        self.emit(format!("eer_step(&frame, {n});"));
    }

    /// From here on, a variable has a value.
    pub(super) fn show(&mut self, id: LocalId) {
        if self.has_steps() && self.body.local(id).shown {
            self.steps.shown.push(Shown { id, first: self.steps.all.len(), last: None });
        }
    }

    /// Runs `f` for the statements of a block. Its variables end there.
    pub(super) fn in_block<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        let before = self.steps.shown.len();
        let result = f(self);
        let end = self.steps.all.len();
        for v in self.steps.shown[before..].iter_mut().filter(|v| v.last.is_none()) {
            v.last = Some(end);
        }
        result
    }

    /// The tables of this function, and its frame. This goes before its statements.
    pub(super) fn frame(&mut self) {
        let steps = std::mem::take(&mut self.steps);
        self.at = self.func.span;
        let end = steps.all.len().max(1);
        let places: Vec<String> = steps
            .all
            .iter()
            .map(|s| format!("{{{}, {}}}", s.line, s.column))
            .chain(steps.all.is_empty().then(|| "{0, 0}".into()))
            .collect();
        let (mut table, mut addresses) = (String::new(), String::new());
        for v in &steps.shown {
            let local = self.body.local(v.id);
            let cell = match self.g.is_shared(local) {
                true => format!("offsetof(struct {}, v)", self.g.cell(local.ty)),
                false => "0".into(),
            };
            let _ = write!(
                table,
                "{{{}, {}, {}, {cell}, {}}}, ",
                names::c_string(local.name.as_str().as_bytes()),
                v.first,
                v.last.unwrap_or(end),
                self.g.shape(local.ty)
            );
            let _ = write!(addresses, "&{}, ", self.local(v.id));
        }
        // C has no empty arrays.
        if table.is_empty() {
            (table, addresses) = ("{0}".into(), "0".into());
        }
        let file = names::c_string(self.g.sources.file(self.func.span.file).name.as_bytes());
        let name = names::c_string(self.func.name.as_bytes());
        self.emit(format!("static const EerPosition steps[] = {{{}}};", places.join(", ")));
        self.emit(format!("static const EerVariable variables[] = {{{table}}};"));
        self.emit(format!("static u8 breaks[{end}];"));
        self.emit(format!(
            "static const EerCode code = {{{name}, {file}, steps, {}, variables, {}, breaks}};",
            steps.all.len(),
            steps.shown.len()
        ));
        self.emit("static const EerCode *const listed __attribute__((used, section(EER_CODE_SECTION))) = &code;");
        self.emit(format!("void *const places[] = {{{addresses}}};"));
        self.emit("EerFrame frame __attribute__((cleanup(eer_leave))) = {.code = &code, .places = places};");
        self.emit("eer_enter(&frame);");
    }
}

impl Gen<'_> {
    /// The address of the description of a type for the debugger.
    fn shape(&self, ty: Ty) -> String {
        self.shapes.borrow_mut().insert(ty);
        format!("&S{}", ty.0)
    }

    /// Part of the description of a class or an array, which leads to its members.
    pub(super) fn object_shape(&self, name: &str) -> String {
        if self.debug { format!(", .shape = &O{name}") } else { String::new() }
    }

    fn shown_type(&self, ty: Ty) -> String {
        match self.program.types.kind(ty) {
            TyKind::Ptr(to, _) => format!("{}*", self.shown_type(*to)),
            TyKind::Fixed(elem, n) => format!("{}[{n}]", self.shown_type(*elem)),
            _ => self.type_name(ty),
        }
    }

    /// The members of an object or a struct, whose C type is `container`.
    fn member_table(&self, container: &str, members: &[Member]) -> String {
        let mut out = String::new();
        for &m in members {
            let (name, ty, cell) = match m {
                Member::Field(c, i) => (self.class(c).fields[i as usize].name, self.member_type(m).1, None),
                Member::Capture(c, i) => {
                    let v = &self.class(c).captures[i as usize];
                    let is_shared = self.program.cells[v.cell.0 as usize].mutated;
                    (v.name, v.ty, is_shared.then(|| self.cell(v.ty)))
                }
            };
            let cell = cell.map_or("0".into(), |c| format!("offsetof(struct {c}, v)"));
            let _ = write!(
                out,
                "{{{}, offsetof({container}, {}), {cell}, {}}}, ",
                names::c_string(name.as_str().as_bytes()),
                self.member_name(m),
                self.shape(ty)
            );
        }
        if out.is_empty() { "{0}".into() } else { out }
    }

    /// What objects of the classes in the program consist of.
    pub(super) fn object_shapes(&self) -> String {
        let mut out = String::new();
        for &c in &self.live.classes {
            let ty = self.class(c).ty;
            if self.program.types.elem(ty).is_some() || c == ClassId::STRING {
                continue;
            }
            let (container, name) = (self.object_type(c), self.descriptor(ty));
            if self.program.types.is_struct(ty) {
                let shape = self.shape(ty);
                let _ = writeln!(
                    out,
                    "static const EerShape O{name} = {{EER_SHAPE_STRUCT, \"\", 0, offsetof({container}, v), {shape}}};"
                );
                continue;
            }
            let members = self.members(c);
            let table = self.member_table(&container, &members);
            let _ = writeln!(
                out,
                "static const EerShape O{name} = {{EER_SHAPE_OBJECT, \"\", 0, {}, NULL, (const EerField[]) {{{table}}}}};",
                members.len()
            );
        }
        for &ty in &self.live.arrays {
            let elem = self.program.types.elem(ty).unwrap();
            let (cty, shape) = (self.cty(elem), self.shape(elem));
            let _ = writeln!(out, "static const EerShape OA{} = {{EER_SHAPE_OBJECT, \"\", sizeof({cty}), 0, {shape}}};", ty.0);
        }
        out
    }

    /// The variables outside of functions.
    pub(super) fn global_table(&self) -> String {
        let (mut out, mut count) = (String::new(), 0);
        for &id in &self.live.globals {
            let global = &self.program.globals[id.0 as usize];
            if self.sources.is_std(global.span) || global.name.contains(['$', ' ']) {
                continue;
            }
            count += 1;
            let _ = write!(
                out,
                "{{{}, (void*) &{}, {}}}, ",
                names::c_string(global.name.as_bytes()),
                self.global_name(id),
                self.shape(global.ty)
            );
        }
        if out.is_empty() {
            out = "{0}".into();
        }
        format!("const EerGlobal eer_debug_globals[] = {{{out}}};\nconst i32 eer_debug_global_count = {count};\n")
    }

    /// All types that the tables mention.
    pub(super) fn shapes(&self) -> String {
        let (mut out, mut first, mut done) = (String::new(), String::new(), BTreeSet::new());
        loop {
            let next = self.shapes.borrow().iter().copied().find(|t| !done.contains(t));
            let Some(ty) = next else { break };
            done.insert(ty);
            let cty = if ty == Ty::VOID { "char".into() } else { self.cty(ty) };
            let (kind, rest) = match *self.program.types.kind(ty) {
                TyKind::Struct(c) => {
                    let members = self.members(c);
                    let table = self.member_table(&cty, &members);
                    ("STRUCT", format!("{}, NULL, (const EerField[]) {{{table}}}", members.len()))
                }
                TyKind::Fixed(elem, n) => ("FIXED", format!("{n}, {}", self.shape(elem))),
                TyKind::Boxed(of) => ("NULLABLE", format!("offsetof({cty}, present), {}", self.shape(of))),
                TyKind::Ptr(to, _) => ("POINTER", format!("0, {}", self.shape(to))),
                _ => {
                    let kind = match ty {
                        Ty::VOID => "NOTHING",
                        Ty::BOOL => "BOOL",
                        Ty::CHAR => "CHAR",
                        Ty::FLOAT => "FLOAT",
                        Ty::DOUBLE => "DOUBLE",
                        _ => match ty.int_ty() {
                            Some(t) if t.signed => "SIGNED",
                            Some(_) => "UNSIGNED",
                            None => "REFERENCE",
                        },
                    };
                    (kind, "0".into())
                }
            };
            let name = names::c_string(self.shown_type(ty).as_bytes());
            let _ = writeln!(first, "extern const EerShape S{};", ty.0);
            let _ = writeln!(out, "const EerShape S{} = {{EER_SHAPE_{kind}, {name}, sizeof({cty}), {rest}}};", ty.0);
        }
        first + &out
    }
}

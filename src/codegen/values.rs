//! Values that are stored in place and are more than a number or a reference: structs, and what
//! contains them. Here is how they look in C, how much space they take, and where the collector
//! finds references in them.

use super::classes::Member;
use super::{is_atom, names, Gen};
use crate::ir::FuncId;
use crate::types::{ClassId, Ty, TyKind};
use std::collections::BTreeSet;
use std::fmt::Write;

/// With more references than this in one object, the collector looks at every word instead.
const MAX_REFS: usize = 64;

impl<'a> Gen<'a> {
    /// The name for a type that the runtime does not know. Its definition is added to the
    /// program.
    pub(super) fn value_type(&self, ty: Ty) -> String {
        self.values.borrow_mut().insert(ty);
        match self.program.types.kind(ty) {
            TyKind::Struct(c) => self.struct_name(*c),
            TyKind::Boxed(s) => format!("{}n", self.value_type(*s)),
            TyKind::Ptr(..) => format!("p{}", ty.0),
            TyKind::Fixed(..) => format!("fixed{}", ty.0),
            kind => unreachable!("not a value with a type of its own: {kind:?}"),
        }
    }

    pub(super) fn has_own_type(&self, ty: Ty) -> bool {
        match self.program.types.kind(ty) {
            TyKind::Struct(_) | TyKind::Fixed(..) => true,
            TyKind::Boxed(s) => self.has_own_type(*s),
            _ => false,
        }
    }

    /// The definitions of all these types. This comes last, when it is known which ones the
    /// code mentions.
    pub(super) fn value_types(&self, out: &mut String) {
        let mut definitions = String::new();
        let mut done = BTreeSet::new();
        // Every type that is mentioned below needs a definition.
        self.aliases.borrow().values().for_each(|ty| drop(self.cty(*ty)));
        loop {
            // Defining one type may bring up another.
            let next = self.values.borrow().iter().copied().find(|t| !done.contains(t));
            let Some(ty) = next else { break };
            self.define(ty, &mut done, &mut definitions);
        }
        for ty in done.into_iter().filter(|ty| self.has_own_type(*ty)) {
            let name = self.value_type(ty);
            let _ = writeln!(out, "typedef struct {name} {name};");
        }
        out.push_str(&definitions);
        for (name, ty) in self.aliases.borrow().iter() {
            let ty = if name == "ref" { "void*".into() } else { self.cty(*ty) };
            let _ = writeln!(out, "struct EER_ANY A_{name} {{ {ty} v; }};");
        }
    }

    /// C has to know the types of all parts before the whole.
    fn define(&self, ty: Ty, done: &mut BTreeSet<Ty>, out: &mut String) {
        let is_ptr = self.program.types.is_ptr(ty);
        if !(self.has_own_type(ty) || is_ptr) || !done.insert(ty) {
            return;
        }
        if is_ptr {
            // The struct that it points at may still be unknown.
            let _ = writeln!(out, "EER_ELEM({}, {})", self.cty(ty), self.value_type(ty));
            return;
        }
        let mut parts = String::new();
        match *self.program.types.kind(ty) {
            TyKind::Struct(c) => {
                for m in self.members(c) {
                    let (part, ty) = self.member_type(m);
                    self.define(ty, done, out);
                    let _ = writeln!(parts, "    {part} {};", self.member_name(m));
                }
                if parts.is_empty() {
                    parts.push_str("    char nothing;\n");
                }
            }
            TyKind::Fixed(elem, n) => {
                self.define(elem, done, out);
                let _ = writeln!(parts, "    {} v[{n}];", self.cty(elem));
            }
            TyKind::Boxed(s) => {
                self.define(s, done, out);
                let _ = writeln!(parts, "    {} value;\n    bool present;", self.cty(s));
            }
            _ => {}
        }
        let name = self.value_type(ty);
        let layout = match *self.program.types.kind(ty) {
            TyKind::Struct(c) => {
                let (class, mut text) = (self.class(c), String::new());
                if class.is_packed {
                    text.push_str(" __attribute__((packed))");
                }
                if class.align > 1 {
                    let _ = write!(text, " __attribute__((aligned({})))", class.align);
                }
                text
            }
            _ => String::new(),
        };
        let any = if self.live.reinterprets { "EER_ANY " } else { "" };
        let _ = writeln!(out, "struct {any}{name} {{\n{parts}}}{layout};\nEER_ELEM({name}, {name})");
    }

    /// `*pointer`. When the program treats memory as something else than it is, C must not
    /// conclude from the types which memory cannot be the same.
    pub(super) fn pointee(&self, pointer: &str, ty: Ty) -> String {
        let TyKind::Ptr(to, volatile) = *self.program.types.kind(ty) else { unreachable!("not a pointer") };
        if !self.live.reinterprets {
            return format!("(*{pointer})");
        }
        let name = self.elem_name(to);
        let text = format!("((struct A_{name}{}*) {pointer})->v", if volatile { " volatile" } else { "" });
        self.aliases.borrow_mut().insert(name, to);
        text
    }

    /// `place.member`, for a struct that is stored in place.
    pub(super) fn part(&self, place: &str, m: Member) -> String {
        let pointer = place.strip_prefix("(*").and_then(|p| p.strip_suffix(')'));
        match pointer.filter(|p| is_atom(p)) {
            Some(pointer) => format!("{pointer}->{}", self.member_name(m)),
            None => format!("{place}.{}", self.member_name(m)),
        }
    }

    // ----- size -----

    /// Size and alignment of a value in memory.
    pub(super) fn layout(&self, ty: Ty) -> (u32, u32) {
        let size = match ty {
            Ty::BOOL | Ty::BYTE | Ty::UBYTE => 1,
            Ty::SHORT | Ty::USHORT => 2,
            Ty::INT | Ty::UINT | Ty::CHAR | Ty::FLOAT => 4,
            _ => match self.program.types.kind(ty) {
                TyKind::Struct(c) => {
                    let class = self.class(*c);
                    let (mut size, mut align) = (0, class.align);
                    for m in self.members(*c) {
                        let mut part = self.layout(self.member_type(m).1);
                        if class.is_packed {
                            part.1 = 1;
                        }
                        size = align_up(size, part.1) + part.0;
                        align = align.max(part.1);
                    }
                    return (align_up(size.max(1), align), align);
                }
                TyKind::Fixed(elem, n) => {
                    let (size, align) = self.layout(*elem);
                    return (size * n, align);
                }
                TyKind::Boxed(value) => {
                    let (size, align) = self.layout(*value);
                    return (align_up(size + 1, align), align);
                }
                _ => 8,
            },
        };
        (size, size)
    }

    // ----- references -----

    /// Whether the collector has to look at a value to find all objects.
    pub(super) fn has_refs(&self, ty: Ty) -> bool {
        self.ref_paths(ty).is_none_or(|paths| !paths.is_empty())
    }

    /// Where a value has references, as C would write it: `.m5_from.m4_name`. `None` if it has
    /// a pointer, which may lead into the middle of an object or to somewhere else.
    fn ref_paths(&self, ty: Ty) -> Option<Vec<String>> {
        let inside = |path: String, ty: Ty| -> Option<Vec<String>> {
            Some(self.ref_paths(ty)?.into_iter().map(|rest| format!("{path}{rest}")).collect())
        };
        match self.program.types.kind(ty) {
            _ if self.program.types.is_ref(ty) => Some(vec![String::new()]),
            TyKind::Struct(c) => {
                let parts = self.members(*c).into_iter();
                let parts = parts.map(|m| inside(format!(".{}", self.member_name(m)), self.member_type(m).1));
                parts.collect::<Option<Vec<_>>>().map(|parts| parts.concat())
            }
            TyKind::Boxed(value) => inside(".value".into(), *value),
            TyKind::Fixed(elem, n) => {
                let each = self.ref_paths(*elem)?;
                // Beyond the limit, how many there are makes no difference.
                let count = if each.is_empty() { 0 } else { (*n as usize).min(MAX_REFS + 1) };
                Some((0..count).flat_map(|i| each.iter().map(move |rest| format!(".v[{i}]{rest}"))).collect())
            }
            TyKind::Ptr(..) => None,
            _ => Some(Vec::new()),
        }
    }

    /// The kind of an object and the list of its references, for its description. `parts` are
    /// the members of the C type `container`.
    pub(super) fn refs(&self, kind: &str, container: &str, parts: &[(String, Ty)]) -> String {
        let mut all = Vec::new();
        for (name, ty) in parts {
            let Some(paths) = self.ref_paths(*ty) else { return ".kind = EER_KIND_CONSERVATIVE".into() };
            all.extend(paths.iter().map(|path| format!("offsetof({container}, {name}{path})")));
        }
        match all.len() {
            0 => format!(".kind = EER_KIND_{kind}"),
            n if n > MAX_REFS => ".kind = EER_KIND_CONSERVATIVE".into(),
            n => format!(".kind = EER_KIND_{kind}, .ref_count = {n}, .refs = (const u32[]) {{{}}}", all.join(", ")),
        }
    }

    // ----- copies of text -----

    /// Whether a value has a `string` in it. Two copies of that use the same text until one of them
    /// changes it, so every copy has to mark the text as shared.
    pub(super) fn has_text(&self, ty: Ty) -> bool {
        match self.program.types.kind(ty) {
            TyKind::Struct(c) if Some(*c) == self.program.string => true,
            TyKind::Struct(c) => self.members(*c).into_iter().any(|m| self.has_text(self.member_type(m).1)),
            TyKind::Boxed(of) | TyKind::Fixed(of, _) => self.has_text(*of),
            _ => false,
        }
    }

    /// The function that copies such a value from a place.
    pub(super) fn copy_function(&self, ty: Ty) -> String {
        self.copied.borrow_mut().insert(ty);
        format!("copy_{}", self.elem_name(ty))
    }

    /// The one that marks the text in elements of an array, after they were copied.
    pub(super) fn share_elements(&self, ty: Ty) -> String {
        self.copied.borrow_mut().insert(ty);
        format!("share_{}", self.elem_name(ty))
    }

    pub(super) fn copy_functions(&self, out: &mut String) {
        for &ty in self.copied.borrow().iter() {
            let (name, cty) = (self.elem_name(ty), self.cty(ty));
            let mut marks = String::new();
            self.mark_text(ty, "v", 0, &mut marks);
            let _ = writeln!(out, "EER_INLINE {cty} copy_{name}(const {cty} *from) {{\n    {cty} v = *from;\n{marks}    return v;\n}}");
            let _ = writeln!(
                out,
                "static void share_{name}(void *elements, i64 n) {{\n    for (i64 i = 0; i < n; i++) copy_{name}(({cty}*) elements + i);\n}}"
            );
        }
    }

    pub(super) fn mark_text(&self, ty: Ty, place: &str, depth: usize, out: &mut String) {
        match *self.program.types.kind(ty) {
            _ if !self.has_text(ty) => {}
            TyKind::Struct(c) if Some(c) == self.program.string => {
                let field = Member::Field(c, 0);
                let text = format!("{place}.{}", self.member_name(field));
                let class = self.program.types.class_of(self.member_type(field).1).expect("the class of the text");
                let i = self.class(class).fields.iter().position(|f| f.name.as_str() == "isShared").unwrap();
                let flag = self.member(&text, Member::Field(class, i as u32));
                let _ = writeln!(out, "    if ({text}) {flag} = true;");
            }
            TyKind::Struct(c) => {
                for m in self.members(c) {
                    self.mark_text(self.member_type(m).1, &format!("{place}.{}", self.member_name(m)), depth, out);
                }
            }
            TyKind::Boxed(of) => self.mark_text(of, &format!("{place}.value"), depth, out),
            TyKind::Fixed(of, n) => {
                let _ = writeln!(out, "    for (i32 i{depth} = 0; i{depth} < {n}; i{depth}++) {{");
                self.mark_text(of, &format!("{place}.v[i{depth}]"), depth + 1, out);
                out.push_str("    }\n");
            }
            _ => {}
        }
    }

    // ----- objects that hold a struct -----

    /// The C type of the objects of a class. Those of a struct hold a copy of it.
    pub(super) fn object_type(&self, c: ClassId) -> String {
        let name = self.struct_name(c);
        match self.program.types.is_struct(self.class(c).ty) {
            true => format!("struct B{}", &name[1..]),
            false => format!("struct {name}"),
        }
    }

    /// The value that an object holds, such as the `int` in an `Integer`.
    pub(super) fn held(&self, object: &str, c: ClassId) -> String {
        match self.program.types.is_struct(self.class(c).ty) {
            true => format!("(({}*) {object})->v", self.object_type(c)),
            false => self.member(object, Member::Field(c, 0)),
        }
    }

    /// The struct whose address a method gets as `this`.
    pub(super) fn struct_of_method(&self, f: FuncId) -> Option<ClassId> {
        let f = &self.program.funcs[f.0 as usize];
        let TyKind::Ptr(this, _) = self.program.types.kind(*f.params.first().filter(|_| f.has_this)?) else {
            return None;
        };
        self.program.types.class_of(*this)
    }

    /// What a method table has for a method. For one of a struct that is a function that takes
    /// an object with the struct in it.
    pub(super) fn table_entry(&self, f: FuncId) -> String {
        if self.struct_of_method(f).is_none() {
            return self.func_name(f);
        }
        self.unboxing.borrow_mut().insert(f);
        self.unboxing_name(f)
    }

    fn unboxing_name(&self, f: FuncId) -> String {
        format!("b{}_{}", f.0, names::sanitize(&self.program.funcs[f.0 as usize].name))
    }

    /// The functions that `table_entry` asked for.
    pub(super) fn unboxing_methods(&self, out: &mut String) {
        for &id in self.unboxing.borrow().iter() {
            let f = &self.program.funcs[id.0 as usize];
            let this = self.held("o", self.struct_of_method(id).unwrap());
            let (mut params, mut args) = ("void *o".to_string(), format!("&{this}"));
            for (i, ty) in f.params.iter().enumerate().skip(1) {
                let _ = write!(params, ", {} a{i}", self.cty(*ty));
                let _ = write!(args, ", a{i}");
            }
            let give = if f.ret == Ty::VOID { "" } else { "return " };
            let (ret, name, own) = (self.cty(f.ret), self.unboxing_name(id), self.func_name(id));
            let _ = writeln!(out, "static {ret} {name}({params}) {{ {give}{own}({args}); }}");
        }
    }
}

pub(super) fn align_up(offset: u32, align: u32) -> u32 {
    offset.div_ceil(align) * align
}

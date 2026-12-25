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
    /// The name of the C type of a struct or something that contains one. Its definition is
    /// added to the program.
    pub(super) fn value_type(&self, ty: Ty) -> String {
        self.values.borrow_mut().insert(ty);
        match self.program.types.kind(ty) {
            TyKind::Struct(c) => self.struct_name(*c),
            TyKind::Boxed(s) => format!("{}n", self.value_type(*s)),
            kind => unreachable!("not a value with a type of its own: {kind:?}"),
        }
    }

    pub(super) fn has_own_type(&self, ty: Ty) -> bool {
        match self.program.types.kind(ty) {
            TyKind::Struct(_) => true,
            TyKind::Boxed(s) => self.has_own_type(*s),
            _ => false,
        }
    }

    /// The definitions of all these types. This comes last, when it is known which ones the
    /// code mentions.
    pub(super) fn value_types(&self, out: &mut String) {
        let mut definitions = String::new();
        let mut done = BTreeSet::new();
        loop {
            // Defining one type may bring up another.
            let next = self.values.borrow().iter().copied().find(|t| !done.contains(t));
            let Some(ty) = next else { break };
            self.define(ty, &mut done, &mut definitions);
        }
        for ty in done {
            let name = self.value_type(ty);
            let _ = writeln!(out, "typedef struct {name} {name};");
        }
        out.push_str(&definitions);
    }

    /// C has to know the types of all parts before the whole.
    fn define(&self, ty: Ty, done: &mut BTreeSet<Ty>, out: &mut String) {
        if !self.has_own_type(ty) || !done.insert(ty) {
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
            TyKind::Boxed(s) => {
                self.define(s, done, out);
                let _ = writeln!(parts, "    {} value;\n    bool present;", self.cty(s));
            }
            _ => {}
        }
        let name = self.value_type(ty);
        let _ = writeln!(out, "struct {name} {{\n{parts}}};\nEER_ELEM({name}, {name})");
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
                    let (mut size, mut align) = (0, 1);
                    for m in self.members(*c) {
                        let part = self.layout(self.member_type(m).1);
                        size = align_up(size, part.1) + part.0;
                        align = align.max(part.1);
                    }
                    return (align_up(size.max(1), align), align);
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

    pub(super) fn has_refs(&self, ty: Ty) -> bool {
        !self.ref_paths(ty).is_empty()
    }

    /// Where a value has references, as C would write it: `.m5_from.m4_name`.
    fn ref_paths(&self, ty: Ty) -> Vec<String> {
        let inside = |path: String, ty: Ty| {
            self.ref_paths(ty).into_iter().map(move |rest| format!("{path}{rest}"))
        };
        match self.program.types.kind(ty) {
            _ if self.program.types.is_ref(ty) => vec![String::new()],
            TyKind::Struct(c) => {
                let members = self.members(*c).into_iter();
                members.flat_map(|m| inside(format!(".{}", self.member_name(m)), self.member_type(m).1)).collect()
            }
            TyKind::Boxed(value) => inside(".value".into(), *value).collect(),
            _ => Vec::new(),
        }
    }

    /// The kind of an object and the list of its references, for its description. `parts` are
    /// the members of the C type `container`.
    pub(super) fn refs(&self, kind: &str, container: &str, parts: &[(String, Ty)]) -> String {
        let mut all = Vec::new();
        for (name, ty) in parts {
            let paths = self.ref_paths(*ty);
            all.extend(paths.iter().map(|path| format!("offsetof({container}, {name}{path})")));
        }
        match all.len() {
            0 => format!(".kind = EER_KIND_{kind}"),
            n if n > MAX_REFS => ".kind = EER_KIND_CONSERVATIVE".into(),
            n => format!(".kind = EER_KIND_{kind}, .ref_count = {n}, .refs = (const u32[]) {{{}}}", all.join(", ")),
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

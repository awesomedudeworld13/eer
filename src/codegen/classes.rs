//! How classes look in C: their structs, the descriptions that the collector and `instanceof`
//! read, and the tables of their methods.

use super::values::align_up;
use super::{names, Gen};
use crate::ir::FuncId;
use crate::types::{ClassId, Ty, TyKind};
use std::fmt::Write;

/// Something that an object stores.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Member {
    /// A field, with the class that declares it.
    Field(ClassId, u32),
    /// A variable of the function around a lambda or local class.
    Capture(ClassId, u32),
}

impl<'a> Gen<'a> {
    pub(crate) fn struct_name(&self, c: ClassId) -> String {
        format!("C{}_{}", c.0, names::sanitize(short_name(&self.class(c).name)))
    }

    pub(super) fn member_name(&self, m: Member) -> String {
        match m {
            Member::Field(c, i) => {
                let name = self.class(c).fields[i as usize].name;
                format!("m{}_{}", c.0, names::sanitize(name.as_str()))
            }
            Member::Capture(c, i) => {
                let name = self.class(c).captures[i as usize].name;
                format!("c{}_{i}_{}", c.0, names::sanitize(name.as_str()))
            }
        }
    }

    pub(super) fn member_type(&self, m: Member) -> (String, Ty) {
        match m {
            Member::Field(c, i) => {
                let f = &self.class(c).fields[i as usize];
                let volatile = if f.is_volatile { " volatile" } else { "" };
                (format!("{}{volatile}", self.cty(f.ty)), f.ty)
            }
            Member::Capture(c, i) => {
                let v = &self.class(c).captures[i as usize];
                if self.program.cells[v.cell.0 as usize].mutated {
                    return ("void*".into(), Ty::OBJECT);
                }
                (self.cty(v.ty), v.ty)
            }
        }
    }

    /// `object->member`. Every member is always accessed through the struct of the class that
    /// declares it, which tells the C compiler that different fields never overlap.
    pub(crate) fn member(&self, object: &str, m: Member) -> String {
        let (Member::Field(c, _) | Member::Capture(c, _)) = m;
        format!("((struct {}*) {object})->{}", self.struct_name(c), self.member_name(m))
    }

    /// The members of an object in the order in which they are stored: those of the parents
    /// first, so that the same code works on objects of every subclass. Those of a struct stay
    /// in the order of the source.
    pub(super) fn members(&self, c: ClassId) -> Vec<Member> {
        let class = self.class(c);
        if self.program.types.is_struct(class.ty) {
            return (0..class.fields.len()).map(|i| Member::Field(c, i as u32)).collect();
        }
        let mut all = class.parent.map_or(Vec::new(), |p| self.members(p));
        let mut offset = 8;
        for m in &all {
            let (size, align) = self.layout(self.member_type(*m).1);
            offset = align_up(offset, align) + size;
        }
        let fields = (0..class.fields.len()).map(|i| Member::Field(c, i as u32));
        let captures = (0..class.captures.len()).map(|i| Member::Capture(c, i as u32));
        let mut own: Vec<(Member, u32, u32)> = fields
            .chain(captures)
            .map(|m| {
                let (size, align) = self.layout(self.member_type(m).1);
                (m, size, align)
            })
            .collect();
        // Large members first, unless a small one fills a gap.
        while !own.is_empty() {
            let fits = |align: u32| offset % align == 0;
            let best = (0..own.len())
                .max_by_key(|&i| (fits(own[i].2), own[i].2, std::cmp::Reverse(i)))
                .unwrap();
            let (m, size, align) = own.remove(best);
            offset = align_up(offset, align) + size;
            all.push(m);
        }
        all
    }

    /// Whether objects of a class are small enough for the stack.
    pub(super) fn is_small(&self, c: ClassId) -> bool {
        let sizes = self.members(c).into_iter().map(|m| self.layout(self.member_type(m).1).0);
        sizes.sum::<u32>() <= 128
    }

    /// Classes with a struct: those with objects, and their parents.
    fn classes_with_structs(&self) -> Vec<ClassId> {
        let mut all: Vec<ClassId> = Vec::new();
        for c in &self.live.classes {
            let mut next = Some(*c);
            while let Some(c) = next {
                let class = self.class(c);
                if class.c_struct.is_some() || self.program.types.elem(class.ty).is_some() || all.contains(&c) {
                    break;
                }
                all.push(c);
                next = class.parent;
            }
        }
        // Code can also mention fields of a class that never has objects.
        for (i, class) in self.program.classes.iter().enumerate() {
            let c = ClassId(i as u32);
            let is_open = self.program.types.is_open(class.ty);
            let is_struct = self.program.types.is_struct(class.ty);
            if class.fields.is_empty() || is_open || is_struct || class.c_struct.is_some() {
                continue;
            }
            if !all.contains(&c) {
                all.push(c);
            }
        }
        all.sort();
        all
    }

    pub(super) fn structs(&self, out: &mut String) {
        for c in self.classes_with_structs() {
            let _ = writeln!(out, "{} {{\n    const EerType *type;", self.object_type(c));
            if self.program.types.is_struct(self.class(c).ty) {
                let _ = writeln!(out, "    {} v;\n}};", self.cty(self.class(c).ty));
                continue;
            }
            for m in self.members(c) {
                let _ = writeln!(out, "    {} {};", self.member_type(m).0, self.member_name(m));
            }
            out.push_str("};\n");
        }
        for (name, ty) in self.cells.borrow().iter() {
            let cty = if name == "ref" { "void*".into() } else { self.cty(*ty) };
            let _ = writeln!(out, "struct Cell_{name} {{ const EerType *type; {cty} v; }};");
        }
    }

    // ----- descriptions -----

    /// The name of the constant that describes a type to the runtime.
    pub(crate) fn descriptor(&self, ty: Ty) -> String {
        match self.program.types.class_of(ty) {
            Some(c) => format!("T{}_{}", c.0, names::sanitize(short_name(&self.class(c).name))),
            None => format!("A{}", ty.0),
        }
    }

    pub(super) fn descriptors(&self, out: &mut String) {
        for &c in &self.live.classes {
            let class = self.class(c);
            if self.program.types.elem(class.ty).is_some() {
                continue;
            }
            let name = self.descriptor(class.ty);
            if c == ClassId::STRING {
                let _ = writeln!(
                    out,
                    "const EerType eer_string_type = {{.name = \"String\", .package = \"java.lang.\", .size = sizeof(EerString), \
                     .elem_size = 1, .kind = EER_KIND_STRING{}}};\n#define {name} eer_string_type",
                    self.class_parts(c)
                );
                continue;
            }
            let s = self.object_type(c);
            let members: Vec<(String, Ty)> = match self.program.types.is_struct(class.ty) {
                true => vec![("v".into(), class.ty)],
                false => {
                    let members = self.members(c).into_iter();
                    members.map(|m| (self.member_name(m), self.member_type(m).1)).collect()
                }
            };
            let refs = self.refs("OBJECT", &s, &members);
            let mut parts = self.class_parts(c);
            if members.iter().any(|(_, ty)| self.has_text(*ty)) {
                let mut marks = String::new();
                for (member, ty) in &members {
                    self.mark_text(*ty, &format!("(*({s}*) object).{member}"), 0, &mut marks);
                }
                // Not `static`, because `parts::data` takes that for the start of a line of data.
                let _ = writeln!(out, "EER_INLINE void share_{name}(void *object, i64 n) {{\n    (void) n;\n{marks}}}");
                parts = format!(", .share = share_{name}{parts}");
            }
            let shown = names::c_string(class.name.as_bytes());
            let package = names::c_string(class.package.as_bytes());
            let _ = writeln!(
                out,
                "static const EerType {name} = {{.name = {shown}, .package = {package}, .size = sizeof({s}), \
                 {refs}{}{parts}}};",
                self.object_shape(&name)
            );
        }
        for &ty in &self.live.arrays {
            let elem = self.program.types.elem(ty).unwrap();
            let kind = if self.program.types.is_ref(elem) {
                ".kind = EER_KIND_REF_ARRAY".into()
            } else if self.has_refs(elem) {
                self.refs("STRUCT_ARRAY", &format!("struct E_{}", self.elem_name(elem)), &[("v".into(), elem)])
            } else {
                ".kind = EER_KIND_ARRAY".to_string()
            };
            let class = self.program.array_classes.get(&ty);
            let mut parts = class.map_or(String::new(), |c| self.class_parts(*c));
            if self.has_text(elem) {
                let _ = write!(parts, ", .share = {}", self.share_elements(elem));
            }
            // What may be stored in it, for code that only knows it as an array of something else.
            let test = self.program.class_for(elem).and_then(|c| self.live.tests.get(&c));
            if let (Some(n), true) = (test, self.live.checks_elems && elem != Ty::OBJECT && self.program.types.is_ref(elem)) {
                let _ = write!(parts, ", .elem_test = {}", n + 1);
            }
            let shown = names::c_string(self.type_name(ty).as_bytes());
            let parts = self.object_shape(&format!("A{}", ty.0)) + &parts;
            let _ = writeln!(
                out,
                "static const EerType A{} = {{.name = {shown}, .package = \"\", .size = sizeof(EerArray), \
                 .elem_size = sizeof({}), {kind}{parts}}};",
                ty.0,
                self.cty(elem)
            );
        }
        let cells: Vec<(String, Ty)> = self.cells.borrow().iter().map(|(n, t)| (n.clone(), *t)).collect();
        for (name, ty) in cells {
            let refs = self.refs("OBJECT", &format!("struct Cell_{name}"), &[("v".into(), ty)]);
            let _ = writeln!(
                out,
                "static const EerType T_Cell_{name} = {{.name = \"variable\", \
                 .size = sizeof(struct Cell_{name}), {refs}}};"
            );
        }
        out.push('\n');
    }

    /// The parts of a description that `instanceof` and virtual calls use.
    fn class_parts(&self, c: ClassId) -> String {
        let mut out = String::new();
        let mut words = vec![0u32; self.live.tests.len().div_ceil(32)];
        for (test, n) in &self.live.tests {
            if self.live.objects_of(self.program, *test).contains(&c) {
                words[n / 32] |= 1 << (n % 32);
            }
        }
        if !words.is_empty() {
            let words: Vec<String> = words.iter().map(|w| format!("{w:#x}")).collect();
            let _ = write!(out, ", .is = (const u32[]) {{{}}}", words.join(", "));
        }
        if let Some(table) = self.live.tables.get(&c) {
            let entry = |f: &Option<FuncId>| match f {
                Some(f) => format!("(void (*)(void)) {}", self.table_entry(*f)),
                None => "NULL".into(),
            };
            let table: Vec<String> = table.iter().map(entry).collect();
            let _ = write!(out, ", .methods = {{{}}}", table.join(", "));
        }
        out
    }

    /// C code that tells whether an object that is not `null` belongs to a class.
    pub(crate) fn test(&self, object: &str, c: ClassId) -> String {
        if let Some(n) = self.live.tests.get(&c) {
            return format!("(EER_TYPE({object})->is[{}] >> {} & 1)", n / 32, n % 32);
        }
        match self.live.objects_of(self.program, c)[..] {
            [] => "false".into(),
            [only] => format!("(EER_TYPE({object}) == &{})", self.descriptor(self.class(only).ty)),
            _ => unreachable!("the class has a number"),
        }
    }

    /// The name of a type as the program would write it.
    pub(crate) fn type_name(&self, ty: Ty) -> String {
        if let Some(e) = self.program.types.elem(ty) {
            return format!("{}[]", self.type_name(e));
        }
        match self.program.types.kind(ty) {
            TyKind::Class(c) | TyKind::Struct(c) => self.class(*c).name.clone(),
            TyKind::Boxed(p) if p.is_prim() => crate::check::wrapper_name(*p).into(),
            TyKind::Boxed(s) => format!("Nullable<{}>", self.type_name(*s)),
            _ => ty.prim_name().unwrap_or("?").into(),
        }
    }
}

/// The name without type arguments, which would only make the C code harder to read.
fn short_name(name: &str) -> &str {
    if name.contains("->") {
        return "function";
    }
    name.split('<').next().unwrap_or(name)
}

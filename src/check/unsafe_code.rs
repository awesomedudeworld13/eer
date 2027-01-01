//! Pointers, and the other things that only `unsafe` code may do.

use super::class::Class;
use super::*;
use crate::ast::{BinOp, Expr as Ast, ExprKind as AstKind, FieldDecl, FuncDecl};
use crate::ir::{Const, Expr, ExprKind, Stmt, StmtKind};
use crate::parser::strip_parens;
use crate::types::Types;

/// `int` constants below this are more likely addresses that have lost their upper half.
const LOWEST_ERROR_CODE: i128 = -4096;

impl<'a> Checker<'a> {
    /// Reports something that is only allowed in `unsafe` code, if this is not that. Once per
    /// statement is enough.
    pub(crate) fn need_unsafe(&mut self, what: &str, span: Span) {
        let cx = self.cx();
        if cx.unsafe_depth > 0 || std::mem::replace(&mut cx.reported_unsafe, true) {
            return;
        }
        self.report(
            Diagnostic::error(span, format!("{what} is only allowed in `unsafe` code"))
                .help("put it into `unsafe { ... }`, or mark the function as `unsafe`"),
        );
    }

    pub(crate) fn check_unsafe_call(&mut self, called: &FuncDecl, span: Span) {
        if called.mods.is_unsafe {
            self.need_unsafe(&format!("calling `{}`", called.name), span);
        }
    }

    /// Checks the first value of a field. That of an `unsafe` field may use pointers.
    pub(crate) fn first_value(&mut self, field: &FieldDecl, init: &Ast, ty: Ty) -> Expr {
        let depth = usize::from(field.mods.is_unsafe);
        self.cx().unsafe_depth += depth;
        self.cx().reported_unsafe = false;
        let value = self.expr_to(init, ty);
        self.cx().unsafe_depth -= depth;
        value
    }

    // ----- assembly -----

    /// `asm("code" : "=r"(output) : "r"(input) : "memory");`
    pub(crate) fn asm(&mut self, asm: &ast::Asm, span: Span) -> Vec<Stmt> {
        self.need_unsafe("`asm`", span);
        self.scoped(|c| c.asm_parts(asm, span))
    }

    fn asm_parts(&mut self, asm: &ast::Asm, span: Span) -> Vec<Stmt> {
        let (mut code, mut outputs, mut after) = (Vec::new(), Vec::new(), Vec::new());
        for (i, (how, target)) in asm.outputs.iter().enumerate() {
            let reads = how.starts_with('+');
            if !reads && !how.starts_with('=') {
                self.report(
                    Diagnostic::error(target.span, "assembly code does not say that it writes this")
                        .help(format!("start with `=` for an output, or `+` if it is read, too: `\"={how}\"`")),
                );
                continue;
            }
            let local = match &strip_parens(target).kind {
                AstKind::Name(name) => self.find_local(*name).filter(|id| self.is_plain(*id)),
                _ => None,
            };
            let (ty, start) = match local {
                Some(id) if !reads => (self.cx().locals[id.0 as usize].ty, None),
                _ => {
                    let value = self.expr(target, None);
                    (value.ty, reads.then_some(value))
                }
            };
            self.check_asm_type(ty, target.span);
            let name = Sym::new(&format!("output {i}"));
            let temp = self.new_local(name, ty, true, target.span);
            let cx = self.cx();
            cx.locals[temp.0 as usize].mutated = true;
            cx.scopes.last_mut().unwrap().push((name, temp));
            code.push(Stmt { kind: StmtKind::Let(temp, start), span });
            outputs.push((how.clone(), temp));
            after.push((target, Ast { kind: AstKind::Name(name), ..target.clone() }));
        }
        let mut inputs = Vec::new();
        for (how, value) in &asm.inputs {
            let value = self.expr(value, None);
            self.check_asm_type(value.ty, value.span);
            inputs.push((how.clone(), value));
        }
        let (template, clobbers) = (asm.template.clone(), asm.clobbers.clone());
        let asm = ir::Asm { template, outputs, inputs, clobbers };
        code.push(Stmt { kind: StmtKind::Asm(Box::new(asm)), span });
        for (target, value) in after {
            let first = self.borrowed.len();
            let set = self.assign(target, &value, target.span);
            let set = self.give_back(first, set);
            code.push(Stmt { kind: StmtKind::Expr(set), span });
        }
        code
    }

    fn check_asm_type(&mut self, ty: Ty, span: Span) {
        if !ty.is_error() && !ty.is_prim() && !self.types.is_ptr(ty) {
            let shown = self.show(ty);
            self.error(span, format!("assembly code works on numbers and pointers, and this is of type `{shown}`"));
        }
    }

    // ----- access through pointers -----

    /// `&place`
    pub(crate) fn pointer_to(&mut self, place: &Ast, span: Span) -> Expr {
        let is_this = matches!(strip_parens(place).kind, AstKind::This);
        let place = self.expr(place, None);
        if place.ty.is_error() {
            return Expr::error(span);
        }
        if !place.is_place(&self.types) || (is_this && self.types.is_ref(place.ty)) {
            self.report(
                Diagnostic::error(place.span, "this is only a value and has no address")
                    .help("put it into a variable, and take the address of that"),
            );
            return Expr::error(span);
        }
        self.need_unsafe("taking an address", span);
        self.check_place(&place, span);
        let ty = self.types.ptr(place.ty, is_volatile(&place, &self.classes, &self.globals, &self.types));
        Expr::new(ExprKind::AddrOf(Box::new(place)), ty, span)
    }

    /// `*pointer`
    pub(crate) fn pointee_of(&mut self, pointer: Expr, span: Span) -> Expr {
        let ty = pointer.ty;
        let TyKind::Ptr(to, _) = *self.types.kind(ty) else {
            if !ty.is_error() {
                let shown = self.show(ty);
                let mut d = Diagnostic::error(span, format!("`*` works on pointers, and this is of type `{shown}`"));
                if ty.is_numeric() {
                    d = d.help("for a power, write `pow(a, b)`");
                }
                self.report(d);
            }
            return Expr::error(span);
        };
        if to == Ty::VOID {
            self.report(
                Diagnostic::error(span, "a `void*` does not tell what it points at")
                    .help("cast it first: `(int*) pointer`"),
            );
            return Expr::error(span);
        }
        self.need_unsafe("using what a pointer points at", span);
        Expr::new(ExprKind::Deref(Box::new(pointer)), to, span)
    }

    /// `pointer[index]`
    pub(crate) fn pointer_element(&mut self, pointer: Expr, index: Expr, span: Span) -> Expr {
        let Some(element) = self.pointer_binary(BinOp::Add, &pointer, &index, span) else {
            self.coerce(index, Ty::LONG);
            return Expr::error(span);
        };
        match element.ty.is_error() {
            true => element,
            false => self.pointee_of(element, span),
        }
    }

    /// The struct behind a pointer, for `pointer.name`. The methods that every object has are
    /// those of the pointer itself, and other values stay as they are.
    pub(crate) fn through_pointer(&mut self, value: Expr, name: Sym) -> Expr {
        let TyKind::Ptr(to, _) = *self.types.kind(value.ty) else { return value };
        let has_own = self.wrapper(value.ty).is_some_and(|c| !self.methods_named(c, name).is_empty());
        if has_own || !self.types.is_struct(to) {
            return value;
        }
        let span = value.span;
        self.pointee_of(value, span)
    }

    /// Explains that `p->x` from C is `p.x` here, where it reads as a lambda.
    pub(crate) fn is_arrow_of_c(&mut self, lambda: &ast::Lambda, span: Span) -> bool {
        let [ast::Param { name, ty: None, .. }] = &lambda.params[..] else { return false };
        let Some(id) = self.find_local(*name) else { return false };
        let ty = self.cx().locals[id.0 as usize].ty;
        if !self.types.is_ptr(ty) {
            return false;
        }
        self.report(
            Diagnostic::error(span, format!("`{name} -> ...` is a lambda"))
                .help(format!("for what the pointer `{name}` points at, write `{name}.field`")),
        );
        true
    }

    // ----- arithmetic -----

    /// An operator with a pointer on at least one side.
    pub(crate) fn pointer_binary(&mut self, op: BinOp, l: &Expr, r: &Expr, span: Span) -> Option<Expr> {
        let (lt, rt) = (l.ty, r.ty);
        let (left, right) = (self.types.is_ptr(lt), self.types.is_ptr(rt));
        if !left && !right {
            return None;
        }
        let is_count = |c: &Self, t: Ty| c.types.unboxed(t).unwrap_or(t).is_integral();
        if op.is_comparison() || matches!(op, BinOp::Eq | BinOp::Ne) {
            let is_equality = !op.is_comparison();
            let ty = match (self.converts(lt, rt), self.converts(rt, lt)) {
                (true, _) => rt,
                (_, true) => lt,
                _ if left && right => {
                    let (a, b) = (self.show(lt), self.show(rt));
                    self.report(
                        Diagnostic::error(span, format!("`{a}` and `{b}` cannot be compared with each other"))
                            .help(format!("cast one of them: `({b}) pointer`")),
                    );
                    return Some(Expr::error(span));
                }
                _ => return None,
            };
            if !is_equality && (lt == Ty::NULL || rt == Ty::NULL) {
                return None;
            }
            let (l, r) = (self.coerce(l.clone(), ty), self.coerce(r.clone(), ty));
            return Some(operation(op, l, r, Ty::BOOL, span));
        }
        let (pointer, result) = match op {
            BinOp::Add if left && is_count(self, rt) => (lt, lt),
            BinOp::Add if right && is_count(self, lt) => (rt, rt),
            BinOp::Sub if left && is_count(self, rt) => (lt, lt),
            BinOp::Sub if left && right && self.pointee_type(lt) == self.pointee_type(rt) => (lt, Ty::LONG),
            _ => return None,
        };
        if self.pointee_type(pointer) == Ty::VOID {
            self.report(
                Diagnostic::error(span, "a `void*` does not tell the size of what it points at")
                    .help("cast it to `byte*` to count in bytes"),
            );
            return Some(Expr::error(span));
        }
        self.need_unsafe("calculating with pointers", span);
        let mut side = |e: &Expr| match self.types.is_ptr(e.ty) {
            true => e.clone(),
            false => {
                let count = self.unbox(e.clone());
                self.cast_number(count, Ty::LONG)
            }
        };
        let (l, r) = (side(l), side(r));
        Some(operation(op, l, r, result, span))
    }

    fn pointee_type(&self, pointer: Ty) -> Ty {
        match self.types.kind(pointer) {
            TyKind::Ptr(to, _) => *to,
            _ => Ty::ERROR,
        }
    }

    // ----- conversions -----

    /// Casts from and to pointers that do not happen by themselves.
    pub(crate) fn pointer_cast(&mut self, value: &Expr, to: Ty, span: Span) -> Option<Expr> {
        let from = value.ty;
        let (is_from, is_to) = (self.types.is_ptr(from), self.types.is_ptr(to));
        if !is_from && !is_to {
            return None;
        }
        if is_to && self.types.is_ref(from) {
            let holder = self.wrapper(to)?;
            let ty = self.class(holder).ty;
            if !self.converts(ty, from) {
                return None;
            }
            let object = Expr::new(ExprKind::Downcast(Box::new(value.clone())), ty, span);
            return Some(self.held_pointer(object, to));
        }
        let source = self.types.unboxed(from).unwrap_or(from);
        if !(is_from || source.is_integral()) || !(is_to || to.is_integral()) {
            return None;
        }
        self.need_unsafe("this cast", span);
        if is_from && !is_to && to != Ty::LONG && to != Ty::ULONG {
            let (f, t) = (self.show(from), self.show(to));
            self.report(
                Diagnostic::error(span, format!("`{f}` does not fit in `{t}`"))
                    .help("an address has 64 bits: cast it to `long` or `ulong`"),
            );
            return Some(Expr::error(span));
        }
        let value = self.unbox(value.clone());
        let value = match is_from {
            true => value,
            false => {
                if matches!(value.as_const(), Some(Const::Int(v)) if value.ty == Ty::INT && *v < LOWEST_ERROR_CODE) {
                    self.report(
                        Diagnostic::error(value.span, "this address is a negative `int`")
                            .help("add `L` to its numbers, so that they are of type `long`"),
                    );
                    return Some(Expr::error(span));
                }
                let wide = if value.ty == Ty::ULONG { Ty::ULONG } else { Ty::LONG };
                self.cast_number(value, wide)
            }
        };
        Some(match value.as_const().cloned() {
            Some(c @ Const::Int(_)) if is_to || is_from => Expr::constant(c, to, span),
            _ => Expr::new(ExprKind::Cast(Box::new(value)), to, span),
        })
    }

    /// The pointer in an object of the class `Pointer`, or `null`.
    pub(crate) fn held_pointer(&mut self, object: Expr, to: Ty) -> Expr {
        let span = object.span;
        if let Some(c) = self.types.class_of(object.ty) {
            self.members(c);
        }
        Expr::new(ExprKind::Unbox(Box::new(object)), to, span)
    }

    /// The address as text, such as `0x7ffd42`.
    pub(crate) fn pointer_text(&mut self, pointer: Expr) -> Expr {
        let span = pointer.span;
        let holder = self.wrapper(pointer.ty);
        let methods = holder.map(|c| self.methods_named(c, Sym::new("toString"))).unwrap_or_default();
        let Some(m) = methods.into_iter().find(|m| self.template(*m).is_static) else {
            return Expr::error(span);
        };
        let f = self.instance(m, Vec::new());
        Expr::new(ExprKind::Call(ir::Callee::Func(f), vec![pointer]), Ty::STRING, span)
    }
}

/// Like `make_binary`, but never worked out now: C knows the sizes of the types.
fn operation(op: BinOp, l: Expr, r: Expr, ty: Ty, span: Span) -> Expr {
    Expr::new(ExprKind::Binary(op, Box::new(l), Box::new(r)), ty, span)
}

/// Whether each access to a place has to happen exactly as it is written, because the memory may
/// belong to a device, or another thread may change it: a `volatile` field, or what a `volatile`
/// pointer points at.
pub(crate) fn is_volatile(place: &Expr, classes: &[Class], globals: &[ir::Global], types: &Types) -> bool {
    match &place.kind {
        ExprKind::Field(_, c, i) if classes[c.0 as usize].fields[*i as usize].is_volatile => true,
        ExprKind::Global(id) if globals[id.0 as usize].is_volatile => true,
        ExprKind::Deref(p) => matches!(types.kind(p.ty), TyKind::Ptr(_, true)),
        _ => place.whole(types).is_some_and(|of| is_volatile(of, classes, globals, types)),
    }
}

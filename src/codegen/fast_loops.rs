//! Loops that check their indexes before they start. The C compiler can only work on several
//! elements at once if nothing in a loop can stop it halfway, as a wrong index does. So an inner
//! `for` loop that counts becomes two:
//!
//!     if (all indexes are right from the first round to the last) { the loop without checks }
//!     else { the loop as it is written }
//!
//! The second one makes sure that a wrong index is still reported at the right moment.

use super::func::FnGen;
use super::classes::Member;
use crate::ast::BinOp;
use crate::ir::*;
use crate::types::Ty;
use std::collections::{HashMap, HashSet};

/// Larger loops are left alone, since they would appear twice.
const MAX_SIZE: usize = 250;
/// With fewer rounds, looking ahead takes longer than the checks.
const MIN_ROUNDS: i64 = 4;

/// What is known about the expressions in a loop without checks, by their address.
#[derive(Default)]
pub(super) struct Known {
    /// Values that stay the same in all rounds, and the variable that has them.
    pub values: HashMap<*const Expr, String>,
    /// Indexes that are right in all rounds, as 64-bit numbers.
    pub indexes: HashMap<*const Expr, String>,
}

/// How to get ready for the loop without checks.
pub(super) struct Plan {
    pub known: Known,
    /// Statements that run before the loop. They never fail.
    pub before: Vec<String>,
    /// When the loop can do without checks.
    pub test: String,
    /// The start of that loop. It counts in 64 bits, so that the C compiler sees that it ends.
    pub head: String,
    /// Sets the variable of the loop, at the start of each round and after the last one.
    pub count: String,
    /// References that must stay in use until the end of the loop.
    pub keep: Vec<String>,
}

/// The variable that a `for` loop counts up or down.
struct Counter<'e> {
    id: LocalId,
    goes_up: bool,
    step: &'e Expr,
}

struct Planner<'f, 'g, 'a> {
    f: &'f mut FnGen<'g, 'a>,
    counter: LocalId,
    /// What the loop changes.
    locals: HashSet<LocalId>,
    fields: HashSet<(u32, u32)>,
    globals: HashSet<GlobalId>,
    changes_rows: bool,
    known: Known,
    before: Vec<String>,
    tests: Vec<String>,
    keep: Vec<String>,
    /// The variables that `before` declares, by their value.
    made: HashMap<String, String>,
    /// The loop variable as a 64-bit number.
    round: String,
}

impl<'g, 'a> FnGen<'g, 'a> {
    pub(super) fn plan_loop(&mut self, cond: Option<&Expr>, step: &[Expr], body: &[Stmt]) -> Option<Plan> {
        let (cond, [step]) = (cond?, step) else { return None };
        let counter = self.counter(step)?;
        let ExprKind::Binary(op, left, limit) = &cond.kind else { return None };
        if !matches!(left.kind, ExprKind::Local(id) if id == counter.id) || limit.ty != Ty::INT {
            return None;
        }
        // `<` goes up and `>` goes down. `!=` is no limit for everything beyond it.
        match op {
            BinOp::Lt | BinOp::Le if counter.goes_up => {}
            BinOp::Gt | BinOp::Ge if !counter.goes_up => {}
            _ => return None,
        }
        let mut size = 0;
        if !self.is_simple(body, true, 0, &mut size) || !self.is_simple_expr(limit, 0, &mut size) {
            return None;
        }
        let mut planner = Planner {
            f: self,
            counter: counter.id,
            locals: HashSet::new(),
            fields: HashSet::new(),
            globals: HashSet::new(),
            changes_rows: false,
            known: Known::default(),
            before: Vec::new(),
            tests: Vec::new(),
            keep: Vec::new(),
            made: HashMap::new(),
            round: String::new(),
        };
        planner.find_changes(body);
        if planner.locals.contains(&counter.id) {
            return None;
        }
        let end = planner.fixed_int(limit)?;
        let step = planner.fixed_int(counter.step)?;
        let variable = planner.f.local(counter.id);
        let (first, last) = (planner.f.new_temp(), planner.f.new_temp());
        planner.round = first.clone();
        let end = match op {
            BinOp::Lt => format!("(i64) {end} - 1"),
            BinOp::Gt => format!("(i64) {end} + 1"),
            _ => format!("(i64) {end}"),
        };
        let (low, high) = if counter.goes_up { (&first, &last) } else { (&last, &first) };
        walk(body, &mut |n| {
            if let Node::Expr(e) = n {
                planner.look_at(e, low, high);
            }
        });
        if planner.known.indexes.is_empty() {
            return None;
        }
        let Planner { known, mut before, tests, keep, .. } = planner;
        before.push(format!("i64 {first} = {variable}, {last} = {end};"));
        // The counter must not wrap around.
        let beyond = match counter.goes_up {
            true => format!("{last} + {step} <= INT32_MAX"),
            false => format!("{last} - {step} >= INT32_MIN"),
        };
        let rounds = format!("{step} > 0 && {high} - {low} >= (i64) {MIN_ROUNDS} * {step}");
        let (op, sign) = if counter.goes_up { ("<=", '+') } else { (">=", '-') };
        let head = format!("for (; {first} {op} {last}; {first} {sign}= {step}) {{");
        let count = format!("{variable} = (i32) {first};");
        let test = format!("{rounds} && {beyond} && {}", tests.join(" && "));
        Some(Plan { known, before, test, head, count, keep })
    }

    fn counter<'e>(&self, step: &'e Expr) -> Option<Counter<'e>> {
        let ExprKind::OpAssign { op, place, value, compute: Ty::INT, .. } = &step.kind else { return None };
        let (ExprKind::Local(id), Ty::INT) = (&place.kind, place.ty) else { return None };
        let goes_up = match op {
            BinOp::Add => true,
            BinOp::Sub => false,
            _ => return None,
        };
        // Large steps leave nothing to do at once.
        value.as_const()?;
        (!self.g.is_shared(self.body.local(*id)) && !self.addressed.contains(id)).then_some(Counter { id: *id, goes_up, step: value })
    }

    // ----- which loops qualify -----

    /// Whether code only calculates, and reads and writes variables, fields and arrays. Other code
    /// could change what the loop relies on. `is_loop` is false for functions that a loop calls,
    /// which can only change variables of their own.
    fn is_simple(&self, code: &[Stmt], is_loop: bool, depth: u32, size: &mut usize) -> bool {
        code.iter().all(|s| {
            *size += 1;
            match &s.kind {
                StmtKind::Expr(e) => match &e.kind {
                    ExprKind::Assign(place, _) | ExprKind::OpAssign { place, .. }
                        if !is_loop && !matches!(place.kind, ExprKind::Local(_)) =>
                    {
                        false
                    }
                    _ => self.is_simple_expr(e, depth, size),
                },
                StmtKind::Let(_, e) | StmtKind::Return(e) => {
                    e.iter().all(|e| self.is_simple_expr(e, depth, size))
                }
                StmtKind::If(c, a, b) => {
                    self.is_simple_expr(c, depth, size)
                        && self.is_simple(a, is_loop, depth, size)
                        && self.is_simple(b, is_loop, depth, size)
                }
                StmtKind::Block(None, body) => self.is_simple(body, is_loop, depth, size),
                StmtKind::Break(_) | StmtKind::Continue(_) => true,
                _ => false,
            }
        })
    }

    fn is_simple_expr(&self, e: &Expr, depth: u32, size: &mut usize) -> bool {
        *size += 1;
        if *size > MAX_SIZE {
            return false;
        }
        let types = &self.g.program.types;
        let mut all = |list: &[&Expr]| list.iter().all(|e| self.is_simple_expr(e, depth, size));
        match &e.kind {
            ExprKind::Const(_) => true,
            ExprKind::Local(id) => depth > 0 || !self.g.is_shared(self.body.local(*id)),
            ExprKind::Global(id) => {
                // The first use of a class can run any code.
                let global = &self.g.program.globals[id.0 as usize];
                let is_ready = global.init.is_none_or(|init| self.is_own(self.g.program.inits[init.0 as usize].class));
                !global.is_volatile && is_ready
            }
            ExprKind::Unary(_, a) | ExprKind::Cast(a) | ExprKind::Copy(a) | ExprKind::ArrayLength(a) => all(&[a]),
            ExprKind::Field(a, class, i) => {
                !self.g.class(*class).fields[*i as usize].is_volatile && all(&[a])
            }
            ExprKind::Binary(_, a, b) | ExprKind::And(a, b) | ExprKind::Or(a, b) => all(&[a, b]),
            // A pointer can lead to anything that the loop relies on.
            ExprKind::Index(a, b) => !types.is_ptr(a.ty) && all(&[a, b]),
            ExprKind::Cond(a, b, c) => all(&[a, b, c]),
            ExprKind::Assign(place, value) => (depth == 0 || is_local(place)) && all(&[place, value]),
            ExprKind::OpAssign { place, value, compute, .. } => {
                (compute.is_prim() && types.unboxed(place.ty).is_none())
                    && (depth == 0 || is_local(place))
                    && all(&[place, value])
            }
            ExprKind::Call(Callee::Func(f), args) => {
                let func = &self.g.program.funcs[f.0 as usize];
                let is_ready = func.class_init.is_none() || func.is_std || self.is_own(func.class);
                let is_harmless = match &func.body {
                    Some(body) => depth < 3 && self.is_simple(&body.code, false, depth + 1, size),
                    None => func.is_std && !func.has_effects,
                };
                is_ready && is_harmless && args.iter().all(|a| self.is_simple_expr(a, depth, size))
            }
            // Values that are put aside first, as in `a == b within 0.1`.
            ExprKind::Block(stmts, value) => {
                self.is_simple(stmts, depth == 0, depth, size) && self.is_simple_expr(value, depth, size)
            }
            _ => false,
        }
    }

    /// Whether this function belongs to the class, whose static fields are ready then.
    fn is_own(&self, class: Option<u32>) -> bool {
        class.is_some() && class == self.func.class
    }

    fn is_call_of(&self, e: &Expr, name: &str) -> bool {
        matches!(&e.kind, ExprKind::Call(Callee::Func(f), _)
            if self.g.program.funcs[f.0 as usize].is_std && self.g.program.funcs[f.0 as usize].name == name)
    }
}

fn is_local(place: &Expr) -> bool {
    matches!(place.kind, ExprKind::Local(_))
}

impl Planner<'_, '_, '_> {
    fn find_changes(&mut self, body: &[Stmt]) {
        walk(body, &mut |n| {
            let place = match n {
                Node::Stmt(Stmt { kind: StmtKind::Let(id, _), .. }) => {
                    self.locals.insert(*id);
                    return;
                }
                Node::Expr(Expr { kind: ExprKind::Assign(place, _) | ExprKind::OpAssign { place, .. }, .. }) => place,
                _ => return,
            };
            let types = &self.f.g.program.types;
            match &place.root(types).kind {
                ExprKind::Local(id) => drop(self.locals.insert(*id)),
                ExprKind::Global(id) => drop(self.globals.insert(*id)),
                ExprKind::Field(_, class, i) => drop(self.fields.insert((class.0, *i))),
                ExprKind::Index(..) => self.changes_rows |= !place.ty.is_prim(),
                _ => {}
            }
        });
    }

    /// Finds out what is known about an expression in the loop.
    fn look_at(&mut self, e: &Expr, low: &str, high: &str) {
        let (length, index, at) = match &e.kind {
            ExprKind::Index(array, index) => {
                let Some(array_name) = self.fixed_ref(array) else { return };
                self.reuse(array, &array_name);
                (self.length_of(array, &array_name), &**index, &**index as *const Expr)
            }
            ExprKind::Call(_, args) if self.f.is_call_of(e, "String.charAt") => {
                let [text, index] = &args[..] else { return };
                let Some(name) = self.fixed_ref(text) else { return };
                self.reuse(text, &name);
                (self.ascii_length(&name), index, e as *const Expr)
            }
            ExprKind::ArrayLength(_) | ExprKind::Field(..) | ExprKind::Global(_) | ExprKind::Call(..) if e.ty == Ty::INT => {
                if let Some(name) = self.fixed_int(e) {
                    self.known.values.insert(e, name);
                }
                return;
            }
            _ => return,
        };
        let Some((moves, by)) = self.position(index) else { return };
        let (first, last, text) = match moves {
            true => {
                let round = &self.round;
                (format!("{low}{by}"), format!("{high}{by}"), format!("((i64) {round}{by})"))
            }
            false => (format!("(i64) 0{by}"), format!("(i64) 0{by}"), format!("((i64) 0{by})")),
        };
        for test in [format!("{first} >= 0"), format!("{last} < {length}")] {
            if !self.tests.contains(&test) {
                self.tests.push(test);
            }
        }
        self.known.indexes.insert(at, text);
    }

    /// Splits an index into the counter, if that is a part of it, and a fixed distance: `i - k`
    /// gives ` - (i64) k`. If the 64-bit result is a right index, so is the 32-bit one.
    fn position(&mut self, e: &Expr) -> Option<(bool, String)> {
        if matches!(e.kind, ExprKind::Local(id) if id == self.counter) {
            return Some((true, String::new()));
        }
        if let Some(value) = self.fixed_int(e) {
            return Some((false, format!(" + (i64) {value}")));
        }
        match &e.kind {
            ExprKind::Binary(BinOp::Add, a, b) if e.ty == Ty::INT => {
                let (x, y) = (self.position(a)?, self.position(b)?);
                (!(x.0 && y.0)).then(|| (x.0 || y.0, x.1 + &y.1))
            }
            ExprKind::Binary(BinOp::Sub, a, b) if e.ty == Ty::INT => {
                let x = self.position(a)?;
                let y = self.fixed_int(b)?;
                Some((x.0, format!("{} - (i64) {y}", x.1)))
            }
            _ => None,
        }
    }

    /// Declares a variable in front of the loop, once for each value.
    fn make(&mut self, ty: &str, value: String) -> String {
        if let Some(name) = self.made.get(&value) {
            return name.clone();
        }
        let name = self.f.new_temp();
        self.before.push(format!("{ty} {name} = {value};"));
        self.made.insert(value, name.clone());
        name
    }

    /// Reads a reference only once, so that it stays the one whose length was tested.
    fn reuse(&mut self, e: &Expr, name: &str) {
        if !is_local(e) {
            // If it is missing, the other loop finds out why.
            self.need(name);
            self.known.values.insert(e, name.into());
        }
    }

    /// Without this, the loop throws an exception.
    fn need(&mut self, reference: &str) {
        let test = format!("{reference} != NULL");
        if !self.tests.contains(&test) {
            self.tests.push(test);
        }
    }

    /// An `int` that stays the same during the loop, as C that can be repeated.
    fn fixed_int(&mut self, e: &Expr) -> Option<String> {
        if e.ty != Ty::INT {
            return None;
        }
        match &e.kind {
            ExprKind::Const(c) => Some(self.f.g.constant(c, Ty::INT)),
            ExprKind::Local(id) => self.is_fixed(*id).then(|| self.f.local(*id)),
            ExprKind::Binary(op @ (BinOp::Add | BinOp::Sub | BinOp::Mul), a, b) => {
                Some(format!("({} {} {})", self.fixed_int(a)?, op.text(), self.fixed_int(b)?))
            }
            ExprKind::ArrayLength(array) => {
                let name = self.fixed_ref(array)?;
                self.need(&name);
                Some(self.length_of(array, &name))
            }
            ExprKind::Global(id) if !self.globals.contains(id) => {
                Some(self.make("i32", self.f.g.global_name(*id)))
            }
            ExprKind::Field(object, class, i) => {
                let name = self.fixed_object(object, class.0, *i)?;
                self.need(&name);
                let member = self.f.g.member(&name, Member::Field(*class, *i));
                Some(self.make("i32", format!("{name} ? {member} : 0")))
            }
            ExprKind::Call(_, args) if self.f.is_call_of(e, "String.length") => {
                let name = self.fixed_ref(&args[0])?;
                self.need(&name);
                Some(self.make("i32", format!("{name} ? eer_String_length({name}) : 0")))
            }
            _ => None,
        }
    }

    fn is_fixed(&self, id: LocalId) -> bool {
        let f = &self.f;
        id != self.counter
            && !self.locals.contains(&id)
            && !f.g.is_shared(f.body.local(id))
            && !f.addressed.contains(&id)
    }

    /// The name of an object if the loop does not change its field.
    fn fixed_object(&mut self, object: &Expr, class: u32, field: u32) -> Option<String> {
        let is_object = self.f.g.program.types.is_ref(object.ty);
        if !is_object || self.fields.contains(&(class, field)) {
            return None;
        }
        self.fixed_ref(object)
    }

    /// The variable with a reference that stays the same during the loop, which can be `null`.
    fn fixed_ref(&mut self, e: &Expr) -> Option<String> {
        if !self.f.g.program.types.is_ref(e.ty) {
            return None;
        }
        let value = match &e.kind {
            ExprKind::Local(id) => {
                let name = self.is_fixed(*id).then(|| self.f.local(*id))?;
                self.keep(&name);
                return Some(name);
            }
            ExprKind::Global(id) if !self.globals.contains(id) => self.f.g.global_name(*id),
            ExprKind::Field(object, class, i) => {
                let object = self.fixed_object(object, class.0, *i)?;
                let member = self.f.g.member(&object, Member::Field(*class, *i));
                format!("{object} ? {member} : NULL")
            }
            ExprKind::Index(array, index) if !self.changes_rows => {
                let name = self.fixed_ref(array)?;
                let index = self.fixed_int(index)?;
                let length = self.length_of(array, &name);
                format!("(u32) {index} < (u32) {length} ? EER_AT(ref, {name}, {index}) : NULL")
            }
            _ => return None,
        };
        let ty = self.f.g.cty(e.ty);
        let name = self.make(&ty, value);
        self.keep(&name);
        Some(name)
    }

    fn keep(&mut self, name: &str) {
        if !self.keep.iter().any(|k| k == name) {
            self.keep.push(name.into());
        }
    }

    fn length_of(&mut self, array: &Expr, name: &str) -> String {
        match array.kind {
            ExprKind::Local(id) if self.f.has_length(id) => self.f.length(id),
            _ => self.make("i32", format!("eer_len({name})")),
        }
    }

    /// The length of a string, or 0 if its characters have different sizes.
    fn ascii_length(&mut self, name: &str) -> String {
        self.make("i32", format!("{name} && EER_IS_ASCII({name}) ? eer_String_length({name}) : 0"))
    }
}

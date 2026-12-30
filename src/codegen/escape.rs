//! Finds objects that nobody can refer to any more once the block that makes them ends. They need
//! no memory from the collector: a variable of the function holds them, and the C compiler often
//! keeps only what is needed of them in registers.
//!
//! The only such objects are those that go straight into a variable of their own or to a function,
//! since anything else might live longer: in `last = p`, `last` could be from outside the loop.
//! Functions that they are passed to may do more, as long as they do not keep them. The collector
//! needs no help: it looks for references in all of the stack anyway.

use super::live::{Dispatch, Live};
use crate::check::Program;
use crate::ir::*;
use std::collections::{HashMap, HashSet};

type Place = (FuncId, LocalId);

/// What happens with the value of an expression.
#[derive(Clone, Copy)]
enum Fate {
    /// It is only looked at.
    Used,
    /// It goes to a new variable, by a statement of its own.
    New(LocalId),
    /// It goes to a variable in another way, so that it may come from an inner block, or live
    /// longer than the block.
    Kept(LocalId),
    /// The same for an argument of a function.
    Passed(Callee, usize),
    PassedOn(Callee, usize),
    /// It may end up anywhere.
    Lost,
}

struct Finder<'a> {
    program: &'a Program,
    live: &'a Live,
    versions: HashMap<FuncId, Vec<FuncId>>,
    func: FuncId,
    body: &'a Body,
    /// Which variables get the value of a variable.
    flows: HashMap<Place, Vec<Place>>,
    lost: HashSet<Place>,
    /// Variables whose value also goes to another one of the same function.
    copied: HashSet<Place>,
    objects: Vec<(&'a New, Fate, FuncId)>,
}

/// The objects that can be on the stack, by the address of the expression that makes them.
pub(super) fn find(program: &Program, live: &Live) -> HashSet<*const New> {
    let mut versions: HashMap<FuncId, Vec<FuncId>> = HashMap::new();
    for ((class, f), version) in &program.versions {
        if live.classes.binary_search(class).is_ok() {
            versions.entry(*f).or_default().push(*version);
        }
    }
    let empty = Body::default();
    let mut finder = Finder {
        program,
        live,
        versions,
        func: program.main,
        body: &empty,
        flows: HashMap::new(),
        lost: HashSet::new(),
        copied: HashSet::new(),
        objects: Vec::new(),
    };
    for &id in &live.funcs {
        if let Some(body) = &program.funcs[id.0 as usize].body {
            finder.func = id;
            finder.body = body;
            finder.stmts(&body.code);
        }
    }
    finder.spread();
    let mut found = HashSet::new();
    for (object, fate, func) in &finder.objects {
        // Going back to a `try` could bring back old values of the fields.
        let body = program.funcs[func.0 as usize].body.as_ref().expect("it has code");
        let mut makers = object.constructor.iter().chain(&object.after);
        if super::has_try(body) || makers.any(|f| !finder.stays(&Callee::Func(*f), 0)) {
            continue;
        }
        let stays = match fate {
            Fate::New(id) => {
                let place = (*func, *id);
                let local = body.local(*id);
                !local.mutated && !local.hoisted && !finder.lost.contains(&place) && !finder.copied.contains(&place)
            }
            Fate::Passed(callee, i) => finder.stays(callee, *i),
            _ => false,
        };
        if stays {
            found.insert(*object as *const New);
        }
    }
    found
}

impl<'a> Finder<'a> {
    /// Whoever passes a value on to a place where it is lost loses it, too.
    fn spread(&mut self) {
        let mut sources: HashMap<Place, Vec<Place>> = HashMap::new();
        for (from, all) in &self.flows {
            for to in all {
                sources.entry(*to).or_default().push(*from);
            }
        }
        let mut todo: Vec<Place> = self.lost.iter().copied().collect();
        while let Some(place) = todo.pop() {
            for from in sources.get(&place).into_iter().flatten() {
                if self.lost.insert(*from) {
                    todo.push(*from);
                }
            }
        }
    }

    /// The parameters that get an argument, or nothing if that is not known.
    fn targets(&self, callee: &Callee, i: usize) -> Option<Vec<Place>> {
        let all = match callee {
            Callee::Func(f) => vec![*f],
            Callee::Virtual(f) => match self.live.dispatch.get(f) {
                Some(Dispatch::One(f)) => vec![*f],
                Some(Dispatch::Slot(_)) => self.versions.get(f)?.clone(),
                Some(Dispatch::Never) | None => Vec::new(),
            },
        };
        let param = |f: &FuncId| {
            let func = &self.program.funcs[f.0 as usize];
            // A virtual method of a struct gets the address of something inside the object.
            let is_inside = i == 0 && matches!(callee, Callee::Virtual(_)) && self.program.types.is_ptr(func.params[0]);
            Some((*f, *func.body.as_ref().filter(|_| !is_inside)?.params.get(i)?))
        };
        all.iter().map(param).collect()
    }

    /// Whether functions do not keep an argument. Only for the end, when all is known.
    fn stays(&self, callee: &Callee, i: usize) -> bool {
        self.targets(callee, i).is_some_and(|all| all.iter().all(|place| !self.lost.contains(place)))
    }

    fn goes(&mut self, id: LocalId, fate: Fate) {
        let from = (self.func, id);
        let to = match fate {
            Fate::Used => return,
            Fate::Lost => None,
            Fate::New(to) | Fate::Kept(to) => {
                self.copied.insert(from);
                (!self.is_shared(to)).then(|| vec![(self.func, to)])
            }
            Fate::Passed(callee, i) | Fate::PassedOn(callee, i) => self.targets(&callee, i),
        };
        match to {
            Some(to) => self.flows.entry(from).or_default().extend(to),
            None => drop(self.lost.insert(from)),
        }
    }

    /// Lambdas can keep it.
    fn is_shared(&self, id: LocalId) -> bool {
        self.body.local(id).cell.is_some_and(|c| self.program.cells[c.0 as usize].mutated)
    }

    fn stmts(&mut self, list: &'a [Stmt]) {
        for s in list {
            match &s.kind {
                StmtKind::Expr(e) => self.expr(e, Fate::Used),
                StmtKind::Let(id, value) => {
                    let fate = if self.is_shared(*id) { Fate::Lost } else { Fate::New(*id) };
                    value.iter().for_each(|e| self.expr(e, fate));
                }
                StmtKind::If(c, a, b) => {
                    self.expr(c, Fate::Used);
                    self.stmts(a);
                    self.stmts(b);
                }
                StmtKind::Loop { cond, step, body, .. } => {
                    cond.iter().chain(step).for_each(|e| self.expr(e, Fate::Used));
                    self.stmts(body);
                }
                StmtKind::Switch(s) => {
                    s.required.iter().chain([&s.subject]).for_each(|e| self.expr(e, Fate::Used));
                    for (test, _) in &s.tests {
                        if let Test::If(e) = test {
                            self.expr(e, Fate::Used);
                        }
                    }
                    s.groups.iter().for_each(|g| self.stmts(g));
                }
                StmtKind::Throw(e) => self.expr(e, Fate::Lost),
                StmtKind::Try(t) => {
                    self.stmts(&t.body);
                    t.handler.iter().chain(&t.finally).for_each(|code| self.stmts(code));
                }
                StmtKind::Block(_, body) => self.stmts(body),
                StmtKind::Break(_) | StmtKind::Continue(_) => {}
                StmtKind::Return(e) => e.iter().for_each(|e| self.expr(e, Fate::Lost)),
                StmtKind::Assert { cond, message, .. } => {
                    self.expr(cond, Fate::Used);
                    message.iter().for_each(|e| self.expr(e, Fate::Lost));
                }
                StmtKind::Asm(asm) => asm.inputs.iter().for_each(|(_, e)| self.expr(e, Fate::Lost)),
            }
        }
    }

    fn all(&mut self, list: impl IntoIterator<Item = &'a Expr>, fate: Fate) {
        list.into_iter().for_each(|e| self.expr(e, fate));
    }

    /// The address of a place goes somewhere, which keeps the object around it alive.
    fn address(&mut self, place: &'a Expr, fate: Fate) {
        match &place.kind {
            ExprKind::Field(a, ..) | ExprKind::Unwrap(a) => self.address(a, fate),
            ExprKind::Index(a, i) => {
                self.address(a, fate);
                self.expr(i, Fate::Used);
            }
            ExprKind::Deref(p) => self.expr(p, fate),
            // Through its address, the variable could get another object.
            ExprKind::Local(id) if self.program.types.is_ref(place.ty) => {
                self.goes(*id, fate);
                self.goes(*id, Fate::Lost);
            }
            _ => self.expr(place, Fate::Lost),
        }
    }

    fn expr(&mut self, e: &'a Expr, fate: Fate) {
        // Code that only runs under some condition has a block of its own in C.
        let inner = match fate {
            Fate::New(id) => Fate::Kept(id),
            Fate::Passed(callee, i) => Fate::PassedOn(callee, i),
            _ => fate,
        };
        match &e.kind {
            ExprKind::Local(id) => self.goes(*id, fate),
            ExprKind::Const(_) | ExprKind::Global(_) | ExprKind::Size(_) | ExprKind::ChangesThis(_) => {}
            ExprKind::Upcast(a) => self.expr(a, fate),
            ExprKind::Downcast(a) | ExprKind::Copy(a) => self.expr(a, inner),
            ExprKind::Cond(c, a, b) => {
                self.expr(c, Fate::Used);
                self.all([&**a, b], inner);
            }
            ExprKind::And(a, b) | ExprKind::Or(a, b) => self.all([&**a, b], Fate::Used),
            ExprKind::Block(stmts, value) => {
                self.stmts(stmts);
                self.expr(value, inner);
            }
            ExprKind::Bind(id, a) => {
                let fate = if self.is_shared(*id) { Fate::Lost } else { Fate::Kept(*id) };
                self.expr(a, fate);
            }
            ExprKind::Assign(place, value) => {
                let is_new = matches!(fate, Fate::Used);
                match &place.kind {
                    ExprKind::Local(id) if is_new && !self.is_shared(*id) => self.expr(value, Fate::Kept(*id)),
                    _ => {
                        self.expr(place, Fate::Used);
                        self.expr(value, Fate::Lost);
                    }
                }
            }
            // Of an object these only read something, which is not the object itself. An array in
            // place stands for its address, though.
            ExprKind::Field(a, ..) | ExprKind::Index(a, _) | ExprKind::Unwrap(a) => {
                let is_address = self.program.types.fixed(e.ty).is_some();
                self.expr(a, if is_address { fate } else { Fate::Used });
                if let ExprKind::Index(_, i) = &e.kind {
                    self.expr(i, Fate::Used);
                }
            }
            ExprKind::Unary(_, a)
            | ExprKind::InstanceOf(a, _)
            | ExprKind::Wrap(a)
            | ExprKind::Unbox(a)
            | ExprKind::Deref(a)
            | ExprKind::ArrayLength(a)
            | ExprKind::ToArray(a) => self.expr(a, Fate::Used),
            // Of pointers, these make other ones.
            ExprKind::Binary(_, a, b) | ExprKind::OpAssign { place: a, value: b, .. } => {
                let is_address = self.program.types.is_ptr(e.ty);
                self.all([&**a, b], if is_address { inner } else { Fate::Used });
            }
            ExprKind::Cast(a) | ExprKind::Box(a) | ExprKind::StackBox(a) => self.expr(a, Fate::Lost),
            ExprKind::AddrOf(place) => self.address(place, inner),
            ExprKind::Text(a, callee) => self.expr(a, Fate::Passed(*callee, 0)),
            ExprKind::Call(callee, args) => {
                for (i, a) in args.iter().enumerate() {
                    self.expr(a, Fate::Passed(*callee, i));
                }
            }
            ExprKind::New(new) => {
                self.objects.push((&**new, fate, self.func));
                self.all(new.presets.iter().map(|(_, _, e)| e), Fate::Lost);
                for (_, _, id) in &new.captures {
                    self.goes(*id, Fate::Lost);
                }
                // The first parameter of a constructor is the object.
                for (i, a) in new.args.iter().enumerate() {
                    let fate = new.constructor.map_or(Fate::Lost, |f| Fate::Passed(Callee::Func(f), i + 1));
                    self.expr(a, fate);
                }
            }
            ExprKind::NewArray(all) => self.all(all, Fate::Used),
            ExprKind::ArrayLit(all) | ExprKind::Concat(all) => self.all(all, Fate::Lost),
            ExprKind::Print(parts, sep, end) => {
                self.all(parts, Fate::Lost);
                self.all(sep.iter().chain(end).map(|e| &**e), Fate::Lost);
            }
        }
    }
}

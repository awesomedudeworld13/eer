//! Finds objects that nobody can refer to any more once the block that makes them ends. They need
//! no memory from the collector: a variable of the function holds them, and the C compiler often
//! keeps only what is needed of them in registers.
//!
//! The only such objects are those that go straight into a variable of their own or to a function,
//! since anything else might live longer: in `last = p`, `last` could be from outside the loop.
//! Functions that they are passed to may do more, as long as they do not keep them. The collector
//! needs no help: it looks for references in all of the stack anyway.
//!
//! The same goes for an object that a function makes and returns, such as the iterator of a list.
//! There is a second version of such a function, which gets the place for the object from the
//! function that calls it.

use super::live::{Dispatch, Live};
use crate::check::Program;
use crate::ir::*;
use crate::types::{ClassId, Ty};
use std::collections::{BTreeSet, HashMap, HashSet};

type Place = (FuncId, LocalId);

#[derive(Default)]
pub(super) struct OnStack {
    /// The addresses of the expressions that make objects.
    pub objects: HashSet<*const New>,
    /// Calls that give the function a place for an object of this class. The key is the address
    /// of the list of arguments.
    pub calls: HashMap<*const Expr, ClassId>,
    /// The functions that need a version for that.
    pub makers: BTreeSet<FuncId>,
    /// Which version of a virtual method runs, where the class of the object is certain.
    pub versions: HashMap<*const Expr, FuncId>,
}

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

/// A new object that an expression stands for.
pub(super) enum Made<'a> {
    Here(&'a New),
    By(&'a Callee, &'a [Expr]),
}

pub(super) fn made(e: &Expr) -> Option<Made<'_>> {
    match &e.kind {
        ExprKind::Upcast(a) => made(a),
        ExprKind::New(new) => Some(Made::Here(new)),
        ExprKind::Call(callee, args) => Some(Made::By(callee, args)),
        _ => None,
    }
}

fn plain(e: &Expr) -> &ExprKind {
    match &e.kind {
        ExprKind::Upcast(a) => plain(a),
        kind => kind,
    }
}

/// What a function returns at each `return`. Going back to a `try` could bring back old values.
fn results(program: &Program, f: FuncId) -> Option<Vec<Option<Made<'_>>>> {
    let func = &program.funcs[f.0 as usize];
    let body = func.body.as_ref().filter(|b| func.ret != Ty::VOID && !super::has_try(b))?;
    let mut results = Vec::new();
    walk(&body.code, &mut |n| {
        if let Node::Stmt(Stmt { kind: StmtKind::Return(Some(e)), .. }) = n {
            results.push(made(e));
        }
    });
    Some(results)
}

struct Finder<'a> {
    program: &'a Program,
    live: &'a Live,
    versions: HashMap<FuncId, Vec<FuncId>>,
    func: FuncId,
    body: &'a Body,
    /// The class of the objects that a function returns, if those are new and all of one class.
    results: HashMap<FuncId, Option<ClassId>>,
    found: OnStack,
    /// Which variables get the value of a variable.
    flows: HashMap<Place, Vec<Place>>,
    lost: HashSet<Place>,
    /// Variables whose value also goes to another one of the same function.
    copied: HashSet<Place>,
    objects: Vec<(&'a New, Fate, FuncId)>,
    calls: Vec<(FuncId, &'a [Expr], Fate, FuncId)>,
}

pub(super) fn find(program: &Program, live: &Live) -> OnStack {
    let mut versions: HashMap<FuncId, Vec<FuncId>> = HashMap::new();
    for ((class, f), version) in &program.versions {
        if live.classes.binary_search(class).is_ok() {
            versions.entry(*f).or_default().push(*version);
        }
    }
    let empty = Body::default();
    let bodies = || live.funcs.iter().filter_map(|id| Some((*id, program.funcs[id.0 as usize].body.as_ref()?)));
    let mut finder = Finder {
        program,
        live,
        versions,
        func: program.main,
        body: &empty,
        results: HashMap::new(),
        found: OnStack::default(),
        flows: HashMap::new(),
        lost: HashSet::new(),
        copied: HashSet::new(),
        objects: Vec::new(),
        calls: Vec::new(),
    };
    for (_, body) in bodies() {
        finder.find_versions(body);
    }
    for (id, body) in bodies() {
        finder.func = id;
        finder.body = body;
        finder.stmts(&body.code);
    }
    finder.spread();
    let mut found = std::mem::take(&mut finder.found);
    finder.found.versions = found.versions.clone();
    let has_try: HashSet<FuncId> = bodies().filter(|(_, body)| super::has_try(body)).map(|(id, _)| id).collect();
    // Going back to a `try` could bring back old values of the fields.
    let stays = |fate: &Fate, func: &FuncId| {
        !has_try.contains(func) && match fate {
            Fate::New(id) => {
                let place = (*func, *id);
                let local = program.funcs[func.0 as usize].body.as_ref().expect("it has code").local(*id);
                !local.mutated && !local.hoisted && !finder.lost.contains(&place) && !finder.copied.contains(&place)
            }
            Fate::Passed(callee, i) => finder.stays(callee, *i),
            _ => false,
        }
    };
    for (object, fate, func) in &finder.objects {
        if stays(fate, func) && finder.is_only_made(object) {
            found.objects.insert(*object);
        }
    }
    let mut makers = HashMap::new();
    for (callee, args, fate, func) in &finder.calls {
        if stays(fate, func) && finder.is_maker(*callee, &mut makers) {
            found.calls.insert(args.as_ptr(), finder.results[callee].expect("it returns an object"));
            found.makers.insert(*callee);
        }
    }
    let mut todo: Vec<FuncId> = found.makers.iter().copied().collect();
    while let Some(f) = todo.pop() {
        for made in results(program, f).into_iter().flatten() {
            if let Some(Made::By(callee, args)) = made {
                let next = finder.target(callee, args).expect("it is known");
                if found.makers.insert(next) {
                    todo.push(next);
                }
            }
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

    /// Whether the constructor does not give the object away.
    fn is_only_made(&self, object: &New) -> bool {
        object.constructor.iter().chain(&object.after).all(|f| self.stays(&Callee::Func(*f), 0))
    }

    /// Whether a function returns nothing but new objects that it does not keep.
    fn is_maker(&self, f: FuncId, known: &mut HashMap<FuncId, bool>) -> bool {
        if let Some(is_maker) = known.get(&f) {
            return *is_maker;
        }
        known.insert(f, false);
        let is_maker = self.results.get(&f).is_some_and(|c| c.is_some())
            && results(self.program, f).into_iter().flatten().all(|made| match made {
                Some(Made::Here(new)) => self.is_only_made(new),
                Some(Made::By(callee, args)) => self.target(callee, args).is_some_and(|f| self.is_maker(f, known)),
                None => false,
            });
        known.insert(f, is_maker);
        is_maker
    }

    /// The class of what a function returns, if that is always a new object of the same one.
    fn result(&mut self, f: FuncId) -> Option<ClassId> {
        if let Some(class) = self.results.get(&f) {
            return *class;
        }
        // Until it is clear, and so for one that calls itself.
        self.results.insert(f, None);
        let classes: Option<HashSet<ClassId>> =
            results(self.program, f)?.into_iter().map(|made| self.class_of(made?)).collect();
        let class = classes.filter(|c| c.len() == 1).and_then(|c| c.into_iter().next());
        self.results.insert(f, class);
        class
    }

    fn class_of(&mut self, made: Made) -> Option<ClassId> {
        match made {
            Made::Here(new) => {
                let class = &self.program.classes[new.class.0 as usize];
                let is_plain = class.c_struct.is_none() && !self.program.types.is_struct(class.ty);
                is_plain.then_some(new.class)
            }
            Made::By(callee, args) => {
                let f = self.target(callee, args)?;
                self.result(f)
            }
        }
    }

    /// Finds virtual methods of objects whose class is certain, since they are made right there.
    fn find_versions(&mut self, body: &'a Body) {
        let mut classes: HashMap<LocalId, ClassId> = HashMap::new();
        walk(&body.code, &mut |n| match n {
            Node::Stmt(Stmt { kind: StmtKind::Let(id, Some(value)), .. }) if !body.local(*id).mutated => {
                // The value itself comes later, but does not need the class of its own variable.
                let class = made(value).and_then(|made| {
                    if let Made::By(Callee::Virtual(f), args) = &made {
                        self.find_version(*f, args, &classes);
                    }
                    self.class_of(made)
                });
                classes.extend(class.map(|c| (*id, c)));
            }
            Node::Expr(Expr { kind: ExprKind::Call(Callee::Virtual(f), args), .. }) => {
                self.find_version(*f, args, &classes);
            }
            _ => {}
        });
    }

    fn find_version(&mut self, f: FuncId, args: &[Expr], classes: &HashMap<LocalId, ClassId>) {
        let class = match args.first().map(|this| (plain(this), made(this))) {
            Some((ExprKind::Local(id), _)) => classes.get(id).copied(),
            Some((_, Some(made))) => {
                if let Made::By(Callee::Virtual(f), args) = &made {
                    self.find_version(*f, args, classes);
                }
                self.class_of(made)
            }
            _ => None,
        };
        let version = class.and_then(|c| self.program.versions.get(&(c, f)));
        self.found.versions.extend(version.map(|v| (args.as_ptr(), *v)));
    }

    /// The only function that a call can lead to.
    fn target(&self, callee: &Callee, args: &[Expr]) -> Option<FuncId> {
        match callee {
            Callee::Func(f) => Some(*f),
            Callee::Virtual(f) => match (self.found.versions.get(&args.as_ptr()), self.live.dispatch.get(f)) {
                (Some(f), _) | (_, Some(Dispatch::One(f))) => Some(*f),
                _ => None,
            },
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

    fn is_of_struct(&self, f: FuncId) -> bool {
        let func = &self.program.funcs[f.0 as usize];
        func.has_this && self.program.types.is_ptr(func.params[0])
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

    /// The value of a part that only runs under some condition can be a variable from inside of it. An
    /// object in there would be gone with its block, while the value is still needed.
    fn leaves_block(&mut self, e: &Expr) {
        let mut e = e;
        let mut is_inside = false;
        loop {
            e = match &e.kind {
                ExprKind::Upcast(a) | ExprKind::Downcast(a) | ExprKind::Copy(a) => a,
                ExprKind::Block(_, value) => {
                    is_inside = true;
                    value
                }
                ExprKind::Local(id) if is_inside => {
                    self.copied.insert((self.func, *id));
                    return;
                }
                _ => return,
            };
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
                self.leaves_block(a);
                self.leaves_block(b);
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
                let target = self.target(callee, args);
                if let (Some(f), false) = (target, args.is_empty()) {
                    self.calls.push((f, args, fate, self.func));
                }
                // Of a virtual method of a struct, it matters that it is one.
                let version = self.found.versions.get(&args.as_ptr()).filter(|f| !self.is_of_struct(**f));
                let callee = version.map_or(*callee, |f| Callee::Func(*f));
                for (i, a) in args.iter().enumerate() {
                    self.expr(a, Fate::Passed(callee, i));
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

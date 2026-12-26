//! What the program really uses. The checker also looks at code that never runs; here only
//! what `main` can reach counts, and of virtual methods only the versions of classes that have
//! objects.

use crate::check::Program;
use crate::ir::*;
use crate::types::{ClassId, Ty};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// How a call of a virtual method finds the right version.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Dispatch {
    /// No object has this method, so the call can only fail.
    Never,
    /// All objects have the same version.
    One(FuncId),
    /// The position in the method table of the object's class.
    Slot(usize),
}

#[derive(Default)]
pub(crate) struct Live {
    pub funcs: Vec<FuncId>,
    /// Classes with objects.
    pub classes: Vec<ClassId>,
    pub arrays: BTreeSet<Ty>,
    pub globals: Vec<GlobalId>,
    pub inits: BTreeSet<InitId>,
    pub dispatch: HashMap<FuncId, Dispatch>,
    /// The method table of each class.
    pub tables: HashMap<ClassId, Vec<Option<FuncId>>>,
    /// The number of each class that objects are tested for, unless a comparison is enough.
    pub tests: BTreeMap<ClassId, usize>,
    /// Some code uses memory as another type than the one it has.
    pub reinterprets: bool,
}

/// Everything that one piece of code refers to.
#[derive(Default)]
pub(crate) struct Uses {
    pub funcs: Vec<FuncId>,
    pub virtuals: Vec<FuncId>,
    pub classes: Vec<ClassId>,
    pub arrays: Vec<Ty>,
    pub globals: Vec<GlobalId>,
    pub assigned: Vec<GlobalId>,
    pub tests: Vec<ClassId>,
    pub prints: bool,
    pub reinterprets: bool,
}

impl Uses {
    pub fn of(program: &Program, code: &[Stmt]) -> Uses {
        let mut uses = Uses::default();
        walk(code, &mut |n| {
            if let Node::Expr(e) = n {
                uses.add(program, e);
            }
        });
        changed_places(code, &program.funcs, &program.types, &mut |place, _| {
            if let ExprKind::Global(id) = place.kind {
                uses.assigned.push(id);
            }
        });
        uses
    }

    fn call(&mut self, callee: &Callee) {
        match callee {
            Callee::Func(f) => self.funcs.push(*f),
            Callee::Virtual(f) => self.virtuals.push(*f),
        }
    }

    fn add(&mut self, program: &Program, e: &Expr) {
        // Two pointers of different types may lead to the same memory if one of them comes from
        // a cast, from an object, or from C.
        self.reinterprets |= program.types.is_ptr(e.ty)
            && match &e.kind {
                ExprKind::Cast(_) | ExprKind::Unbox(_) | ExprKind::Const(Const::Int(_)) => true,
                ExprKind::Call(Callee::Func(f), _) => {
                    matches!(program.funcs[f.0 as usize].linkage, Linkage::C(_))
                }
                _ => false,
            };
        match &e.kind {
            ExprKind::Call(callee, _) | ExprKind::Text(_, callee) => self.call(callee),
            ExprKind::Global(id) => self.globals.push(*id),
            ExprKind::New(new) => {
                if !program.types.is_struct(e.ty) {
                    self.classes.push(new.class);
                }
                self.funcs.extend(new.constructor.iter().chain(&new.after));
            }
            ExprKind::Box(_) | ExprKind::StackBox(_) => {
                self.classes.extend(program.types.class_of(e.ty));
            }
            ExprKind::NewArray(lengths) => {
                let mut ty = e.ty;
                for _ in lengths {
                    self.arrays.push(ty);
                    ty = program.types.elem(ty).unwrap_or(ty);
                }
            }
            ExprKind::ArrayLit(_) => self.arrays.push(e.ty),
            ExprKind::InstanceOf(_, class) => self.tests.push(*class),
            ExprKind::Downcast(_) => self.tests.extend(program.class_for(e.ty)),
            ExprKind::Print(..) => self.prints = true,
            _ => {}
        }
    }
}

impl Live {
    pub fn find(program: &Program) -> Live {
        let mut live = Live::default();
        let mut funcs = HashSet::new();
        let mut classes = BTreeSet::from([ClassId::STRING]);
        let mut virtuals = BTreeSet::new();
        let mut globals = BTreeSet::new();
        let mut tests = BTreeSet::new();
        let mut todo = vec![program.main];
        todo.extend(&program.exported);
        // Variables outside of classes get their values even if nobody uses them, because
        // that may do something.
        for (i, init) in program.inits.iter().enumerate() {
            if init.class.is_none() && !program.funcs[init.func.0 as usize].is_std {
                live.inits.insert(InitId(i as u32));
                todo.push(init.func);
            }
        }
        if let Some(ty) = program.funcs[program.main.0 as usize].params.first() {
            live.arrays.insert(*ty);
        }
        loop {
            while let Some(f) = todo.pop() {
                if !funcs.insert(f) {
                    continue;
                }
                let func = &program.funcs[f.0 as usize];
                let mut inits: Vec<InitId> = func.class_init.into_iter().collect();
                if let Some(body) = &func.body {
                    let uses = Uses::of(program, &body.code);
                    todo.extend(uses.funcs);
                    virtuals.extend(uses.virtuals);
                    classes.extend(uses.classes);
                    for ty in uses.arrays {
                        classes.extend(program.array_classes.get(&ty));
                        live.arrays.insert(ty);
                    }
                    tests.extend(uses.tests);
                    live.reinterprets |= uses.reinterprets;
                    for g in uses.globals {
                        globals.insert(g);
                        inits.extend(program.globals[g.0 as usize].init);
                    }
                }
                while let Some(init) = inits.pop() {
                    if live.inits.insert(init) {
                        let init = &program.inits[init.0 as usize];
                        todo.push(init.func);
                        inits.extend(init.parent);
                    }
                }
            }
            for &c in &classes {
                for &f in &virtuals {
                    todo.extend(program.versions.get(&(c, f)).filter(|v| !funcs.contains(v)));
                }
            }
            if todo.is_empty() {
                break;
            }
        }
        live.funcs = funcs.into_iter().collect();
        live.funcs.sort();
        live.classes = classes.into_iter().collect();
        live.globals = globals.into_iter().collect();
        live.find_versions(program, &virtuals);
        for c in tests {
            if live.objects_of(program, c).len() > 1 {
                let next = live.tests.len();
                live.tests.insert(c, next);
            }
        }
        live
    }

    /// Decides how each virtual method is called. Methods that no class has together can share
    /// a position in the method tables.
    fn find_versions(&mut self, program: &Program, virtuals: &BTreeSet<FuncId>) {
        let mut open = Vec::new();
        for &f in virtuals {
            let versions: Vec<(ClassId, FuncId)> = self
                .classes
                .iter()
                .filter_map(|&c| program.versions.get(&(c, f)).map(|&v| (c, v)))
                .collect();
            let first = versions.first().map(|(_, v)| *v);
            let dispatch = match first {
                None => Dispatch::Never,
                Some(v) if versions.iter().all(|(_, w)| *w == v) => Dispatch::One(v),
                _ => {
                    open.push((f, versions));
                    continue;
                }
            };
            self.dispatch.insert(f, dispatch);
        }
        open.sort_by_key(|(f, versions)| (std::cmp::Reverse(versions.len()), *f));
        for (f, versions) in open {
            let is_free = |tables: &HashMap<ClassId, Vec<Option<FuncId>>>, slot: usize| {
                versions.iter().all(|(c, _)| {
                    tables.get(c).and_then(|t| t.get(slot)).is_none_or(|entry| entry.is_none())
                })
            };
            let slot = (0..).find(|&slot| is_free(&self.tables, slot)).unwrap();
            for (c, v) in versions {
                let table = self.tables.entry(c).or_default();
                if table.len() <= slot {
                    table.resize(slot + 1, None);
                }
                table[slot] = Some(v);
            }
            self.dispatch.insert(f, Dispatch::Slot(slot));
        }
    }

    /// The classes whose objects belong to `c`. Without type arguments, a generic class
    /// stands for all of its versions.
    pub fn objects_of(&self, program: &Program, c: ClassId) -> Vec<ClassId> {
        let class = &program.classes[c.0 as usize];
        let belongs = |other: &ClassId| {
            if let Some(elem) = program.types.elem(class.ty) {
                return *other == c || is_array_of(program, *other, elem);
            }
            let supers = program.classes[other.0 as usize].supertypes();
            let is_instance = program.instances.get(&c).is_some_and(|all| all.contains(other));
            is_instance || supers.iter().any(|s| {
                let same = program.classes[s.0 as usize].template == class.template;
                *s == c || (same && class.args.is_empty())
            })
        };
        self.classes.iter().copied().filter(belongs).collect()
    }
}

/// Whether arrays of the class `c` can be used as arrays of `elem`: a `Circle[]` is also a
/// `Shape[]`.
fn is_array_of(program: &Program, c: ClassId, elem: Ty) -> bool {
    let Some(own) = program.types.elem(program.classes[c.0 as usize].ty) else { return false };
    if own == elem {
        return true;
    }
    match (program.class_for(own), program.class_for(elem)) {
        (Some(own), Some(wanted)) if program.types.is_ref(elem) => {
            match program.types.elem(program.classes[wanted.0 as usize].ty) {
                Some(inner) => is_array_of(program, own, inner),
                None => {
                    program.classes[own.0 as usize].supertypes().contains(&wanted)
                        || program.instances.get(&wanted).is_some_and(|all| all.contains(&own))
                }
            }
        }
        _ => false,
    }
}

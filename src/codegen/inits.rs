//! When static fields and global variables get their values.
//!
//! In Java the static fields of a class are set when the class is first used. Checking for that
//! on every use costs time, so most of them are set before `main` instead. Only where the
//! difference could be noticed, because setting them prints something or depends on something
//! that changes, do they wait for the first use.

use super::live::{Live, Uses};
use crate::ast::ClassKind;
use crate::check::Program;
use crate::ir::*;
use crate::types::{ClassId, Ty, TyKind};
use std::collections::{BTreeSet, HashSet};

#[derive(Default)]
pub(crate) struct Inits {
    /// Set before `main`, in this order.
    pub at_start: Vec<InitId>,
    /// Set on first use.
    pub lazy: BTreeSet<InitId>,
}

struct Walk<'p> {
    program: &'p Program,
    live: &'p Live,
    /// Variables that change after they got their first value.
    changing: HashSet<GlobalId>,
}

/// Everything that happens while the variables of a class are set.
#[derive(Default)]
struct Reached {
    funcs: HashSet<FuncId>,
    /// Other classes that have to be ready.
    inits: BTreeSet<InitId>,
    is_loud: bool,
}

impl Inits {
    pub fn new(program: &Program, live: &Live) -> Inits {
        let mut walk = Walk { program, live, changing: HashSet::new() };
        for &f in &live.funcs {
            let func = &program.funcs[f.0 as usize];
            let Some(body) = &func.body else { continue };
            let own = live.inits.iter().copied().find(|i| program.inits[i.0 as usize].func == f);
            for g in Uses::of(program, &body.code).assigned {
                if own.is_none() || program.globals[g.0 as usize].init != own {
                    walk.changing.insert(g);
                }
            }
        }
        let mut result = Inits::default();
        let mut order: Vec<(InitId, Reached)> =
            live.inits.iter().map(|&i| (i, walk.reached(i))).collect();
        for (i, reached) in &order {
            if reached.is_loud && program.inits[i.0 as usize].class.is_some() {
                result.lazy.insert(*i);
            }
        }
        // In the order of the source, but each after the ones that it needs.
        order.sort_by_key(|(i, _)| {
            let span = program.funcs[program.inits[i.0 as usize].func.0 as usize].span;
            (span.file, span.lo)
        });
        let mut done = HashSet::new();
        fn add(
            i: InitId,
            order: &[(InitId, Reached)],
            done: &mut HashSet<InitId>,
            result: &mut Inits,
        ) {
            if !done.insert(i) || result.lazy.contains(&i) {
                return;
            }
            let (_, reached) = order.iter().find(|(o, _)| *o == i).unwrap();
            for needed in &reached.inits {
                add(*needed, order, done, result);
            }
            result.at_start.push(i);
        }
        for (i, _) in &order {
            add(*i, &order, &mut done, &mut result);
        }
        result
    }
}

impl Walk<'_> {
    fn reached(&self, init: InitId) -> Reached {
        let mut r = Reached::default();
        let own = &self.program.inits[init.0 as usize];
        let mut todo = vec![own.func];
        let mut needed: Vec<InitId> = own.parent.into_iter().collect();
        loop {
            while let Some(i) = needed.pop() {
                if i != init && r.inits.insert(i) {
                    let other = &self.program.inits[i.0 as usize];
                    todo.push(other.func);
                    needed.extend(other.parent);
                }
            }
            let Some(f) = todo.pop() else { return r };
            if !r.funcs.insert(f) {
                continue;
            }
            let func = &self.program.funcs[f.0 as usize];
            r.is_loud |= func.has_effects;
            needed.extend(func.class_init);
            let Some(body) = &func.body else { continue };
            let uses = Uses::of(self.program, &body.code);
            r.is_loud |= uses.prints;
            r.is_loud |= uses.assigned.iter().any(|g| self.program.globals[g.0 as usize].init != Some(init));
            for g in uses.globals {
                let global = &self.program.globals[g.0 as usize];
                needed.extend(global.init);
                let is_own = global.init == Some(init);
                r.is_loud |= !is_own && (self.changing.contains(&g) || !self.never_changes(global.ty));
            }
            todo.extend(uses.funcs);
            for f in uses.virtuals {
                let versions = self.live.classes.iter().filter_map(|&c| self.program.versions.get(&(c, f)));
                todo.extend(versions);
            }
        }
    }

    /// True for types whose objects always stay the same.
    fn never_changes(&self, ty: Ty) -> bool {
        let class = |c: ClassId| &self.program.classes[c.0 as usize];
        match *self.program.types.kind(ty) {
            TyKind::Struct(c) => class(c).fields.iter().all(|f| self.never_changes(f.ty)),
            TyKind::Boxed(value) | TyKind::Fixed(value, _) => self.never_changes(value),
            TyKind::Class(c) => ty == Ty::STRING || class(c).kind == ClassKind::Enum,
            _ => !self.program.types.is_ref(ty),
        }
    }
}

//! `throw` and `try`.
//!
//! A `try` saves the registers and puts itself on the list `eer_tries`. `eer_throw` goes back
//! to the last one on it, so code in which nothing is thrown costs nothing.
//!
//! Going back restores the registers as they were, and with them variables that have changed
//! since. So those are written to a `volatile` copy each time, and read from there. Structs and
//! variables with a pointer to them have to stay in memory instead.

use super::func::FnGen;
use crate::ir::*;
use std::collections::{BTreeSet, HashSet};

/// A `try` around the code that is being generated.
pub(super) struct OpenTry {
    id: TargetId,
    /// The jumps out of it, which `finally` has to continue, if there is one.
    leaving: Option<Vec<Leave>>,
    /// Variables with a copy.
    saved: BTreeSet<LocalId>,
}

/// A way out of a block.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Leave {
    Break(TargetId),
    Continue(TargetId),
    Return,
}

/// What `then_N` says after something was thrown. Higher numbers stand for jumps.
const THROW: usize = 1;

impl FnGen<'_, '_> {
    /// Finds the variables that need a copy, before any code is generated.
    pub(super) fn find_saved(&mut self) {
        let mut all = BTreeSet::new();
        walk(&self.body.code, &mut |n| {
            if let Node::Stmt(Stmt { kind: StmtKind::Try(t), .. }) = n {
                all.extend(self.changed_in(t));
                // Any code may change these.
                all.extend(self.addressed.iter().filter(|id| !self.g.is_shared(self.body.local(**id))));
            }
        });
        (self.pinned, self.copies) = all.into_iter().partition(|id| self.needs_memory(*id));
        for id in self.copies.clone() {
            let (ty, copy) = (self.stored_type(id), self.copy(id));
            self.emit(format!("{ty} volatile {copy};"));
        }
        let params = self.body.params.iter().chain(self.body.captures.iter().map(|c| &c.local));
        let mut declared: Vec<LocalId> = params.copied().collect();
        declared.extend(self.pinned.iter().filter(|id| self.body.local(**id).hoisted));
        declared.into_iter().for_each(|id| self.pin(id));
    }

    /// Whether a variable can change in more ways than by an assignment to all of it.
    fn needs_memory(&self, id: LocalId) -> bool {
        self.addressed.contains(&id) || self.g.has_own_type(self.body.local(id).ty)
    }

    /// Keeps the C compiler from holding a variable in registers, because an `asm` that it does
    /// not look into knows the address.
    pub(super) fn pin(&mut self, id: LocalId) {
        if self.pinned.contains(&id) {
            self.emit(format!("__asm__ volatile(\"\" : : \"r\"(&{}) : \"memory\");", self.local(id)));
        }
    }

    /// Variables from outside that code protected by `t` changes.
    fn changed_in(&self, t: &Try) -> BTreeSet<LocalId> {
        let mut inside = HashSet::new();
        let mut changed = BTreeSet::new();
        let mut visit = |n: Node| match n {
            Node::Stmt(Stmt { kind: StmtKind::Let(id, _), .. })
            | Node::Expr(Expr { kind: ExprKind::Bind(id, _), .. }) => {
                inside.insert(*id);
            }
            Node::Stmt(Stmt { kind: StmtKind::Try(t), .. }) => {
                inside.insert(t.exception);
            }
            _ => {}
        };
        let handler = t.handler.iter().filter(|_| t.finally.is_some());
        for code in [&t.body].into_iter().chain(handler) {
            walk(code, &mut visit);
            changed_places(code, &self.g.program.funcs, &self.g.program.types, &mut |place, _| {
                if let ExprKind::Local(id) = place.kind {
                    changed.insert(id);
                }
            });
        }
        changed.retain(|id| !inside.contains(id) && !self.g.is_shared(self.body.local(*id)));
        changed
    }

    fn copy(&self, id: LocalId) -> String {
        format!("s{}", &self.local(id)[1..])
    }

    /// Call this after code that changes a variable.
    pub(super) fn changed(&mut self, id: LocalId) {
        if self.tries.iter().any(|t| t.saved.contains(&id)) {
            self.emit(format!("{} = {};", self.copy(id), self.local(id)));
        }
    }

    pub(super) fn throw(&mut self, e: &Expr) {
        let v = self.expr(e);
        let v = self.not_null(v, e, "cannot throw an exception");
        self.emit(format!("eer_throw({});", v.c));
    }

    pub(super) fn try_stmt(&mut self, t: &Try) {
        let n = t.id.0;
        let exception = self.local(t.exception);
        let saved = &self.changed_in(t) - &self.pinned;
        self.emit("{");
        self.nested(|g| {
            g.emit(format!("void *{exception} = NULL;"));
            for &id in &saved {
                g.emit(format!("{} = {};", g.copy(id), g.local(id)));
            }
            if t.finally.is_some() {
                g.emit(format!("i32 then_{n} = 0;"));
                if g.func.ret != crate::types::Ty::VOID {
                    let ty = g.g.cty(g.func.ret);
                    g.emit(format!("{ty} result_{n};"));
                }
            }
            let is_twofold = t.handler.is_some() && t.finally.is_some();
            if is_twofold {
                g.emit(format!("volatile bool caught_{n} = false;"));
            }
            g.emit(format!("EerTry try_{n};"));
            g.emit(format!("eer_begin_try(&try_{n});"));
            g.emit(format!("if (!eer_save_registers(try_{n}.registers)) {{"));
            let leaving = t.finally.is_some().then(Vec::new);
            g.tries.push(OpenTry { id: t.id, leaving, saved: saved.clone() });
            g.block(&t.body);
            g.nested(|g| g.emit(format!("eer_end_try(&try_{n});")));
            g.emit("} else {");
            g.nested(|g| {
                g.emit(format!("{exception} = try_{n}.exception;"));
                g.checked.insert(exception.clone());
                for &id in &saved {
                    let name = g.local(id);
                    g.emit(format!("{name} = {};", g.copy(id)));
                    if g.has_length(id) {
                        g.emit(format!("{} = eer_len({name});", g.length(id)));
                    }
                }
                match &t.handler {
                    Some(handler) if is_twofold => {
                        // The same `try` now protects the handler, and then goes on below.
                        g.emit(format!("if (!caught_{n}) {{"));
                        g.nested(|g| {
                            g.emit(format!("caught_{n} = true;"));
                            g.emit(format!("eer_begin_try(&try_{n});"));
                            g.stmts(handler);
                            g.emit(format!("eer_end_try(&try_{n});"));
                        });
                        g.emit(format!("}} else then_{n} = {THROW};"));
                    }
                    Some(handler) => {
                        let open = g.tries.pop().unwrap();
                        g.stmts(handler);
                        g.tries.push(open);
                    }
                    None => g.emit(format!("then_{n} = {THROW};")),
                }
            });
            g.emit("}");
            let open = g.tries.pop().unwrap();
            if let Some(finally) = &t.finally {
                g.emit(format!("finally_{n}:;"));
                g.stmts(finally);
                g.emit(format!("if (then_{n} == {THROW}) eer_throw({exception});"));
                for (i, leave) in open.leaving.unwrap().into_iter().enumerate() {
                    g.emit(format!("if (then_{n} == {}) {{", THROW + 1 + i));
                    let result = (g.func.ret != crate::types::Ty::VOID).then(|| format!("result_{n}"));
                    g.nested(|g| g.leave(leave, result));
                    g.emit("}");
                }
            }
        });
        self.emit("}");
    }

    /// Leaves all blocks up to the target of a jump, or the function. `result` is what the
    /// function returns.
    pub(super) fn leave(&mut self, leave: Leave, result: Option<String>) {
        let stay = match leave {
            Leave::Break(t) | Leave::Continue(t) => self.depths[&t],
            Leave::Return => 0,
        };
        let left = &mut self.tries[stay..];
        let finally = left.iter().rposition(|t| t.leaving.is_some());
        let Some(last) = left.get(finally.unwrap_or(0)) else {
            return self.jump(leave, result);
        };
        let n = last.id.0;
        let Some(i) = finally else {
            // The result may use variables, but not the list of handlers.
            self.emit(format!("eer_end_try(&try_{n});"));
            return self.jump(leave, result);
        };
        let known = left[i].leaving.as_mut().unwrap();
        let position = known.iter().position(|l| *l == leave).unwrap_or_else(|| {
            known.push(leave);
            known.len() - 1
        });
        if let (Leave::Return, Some(v)) = (leave, result) {
            self.emit(format!("result_{n} = {v};"));
        }
        self.emit(format!("then_{n} = {};", THROW + 1 + position));
        self.emit(format!("eer_end_try(&try_{n});"));
        self.emit(format!("goto finally_{n};"));
    }

    fn jump(&mut self, leave: Leave, result: Option<String>) {
        match leave {
            Leave::Break(t) => {
                self.used_breaks.insert(t);
                self.emit(format!("goto break_{};", t.0));
            }
            Leave::Continue(t) => {
                self.used_continues.insert(t);
                self.emit(format!("goto continue_{};", t.0));
            }
            Leave::Return => match result {
                Some(v) => self.emit(format!("return {v};")),
                None => self.emit("return;"),
            },
        }
    }
}

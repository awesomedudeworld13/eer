//! `switch`, as a statement and as an expression with a value.

use super::pattern::both;
use super::*;
use crate::ast::{BinOp, Case, CaseBody, CaseLabel, ExprKind as Ast, Pattern, Switch, TypeExpr, TypeExprKind};
use crate::diag::closest;
use crate::ir::{Const, Expr, ExprKind, Stmt, StmtKind, Test};
use crate::parser::strip_parens;

/// The value that a `switch` gives.
pub(crate) struct Outcome {
    /// The variable that `yield` stores it in.
    local: LocalId,
    goal: Goal,
    /// All values so far. Only their types and constants matter.
    values: Vec<Expr>,
}

#[derive(Clone, Copy)]
pub(crate) enum Goal {
    /// Each value has to convert to this type.
    Exactly(Ty),
    /// The surroundings would like this type, but the values decide.
    About(Option<Ty>),
    /// It is an argument. Then no whole number turns into a character, even if it is a constant.
    Argument,
}

/// What a case takes, for finding out whether one is missing.
#[derive(Clone)]
enum Cover {
    Any,
    Class(ClassId),
    /// A constant of an enum.
    Constant(ClassId, usize),
    Truth(bool),
    Record(ClassId, Vec<Cover>),
}

/// The labels of a `switch`, as far as they have been checked.
struct Labels {
    /// The value that patterns look at, and what constants are compared with.
    value: Expr,
    subject: Expr,
    enumeration: Option<ClassId>,
    tests: Vec<(Test, usize)>,
    default: Option<usize>,
    seen: Vec<(Const, Span)>,
    /// What the cases without a condition take.
    rows: Vec<Vec<Cover>>,
    has_patterns: bool,
    /// A label is wrong, so nobody knows what it takes.
    is_broken: bool,
}

impl<'a> Checker<'a> {
    pub(crate) fn switch_stmt(&mut self, s: &Switch) -> Vec<Stmt> {
        self.switch(s, None).0
    }

    pub(crate) fn switch_expr(&mut self, s: &Switch, goal: Goal, span: Span) -> Expr {
        let local = self.new_local(Sym::new("result"), Ty::ERROR, true, span);
        let (mut code, outcome) = self.switch(s, Some(Outcome { local, goal, values: Vec::new() }));
        let ty = match goal {
            Goal::Exactly(ty) => ty,
            Goal::About(want) => {
                let values = outcome.map_or(Vec::new(), |o| o.values);
                self.common_type_of(&values, want, span)
            }
            Goal::Argument => {
                let values = outcome.map_or(Vec::new(), |o| o.values);
                match self.common_type_of(&values, None, span) {
                    Ty::CHAR if values.iter().any(|v| v.ty != Ty::CHAR) => Ty::INT,
                    ty => ty,
                }
            }
        };
        if ty.is_error() {
            return Expr::error(span);
        }
        self.cx().locals[local.0 as usize].ty = ty;
        ir::change_stmts(&mut code, &mut |s| {
            let StmtKind::Expr(e) = s else { return };
            let ExprKind::Assign(place, value) = &mut e.kind else { return };
            if matches!(place.kind, ExprKind::Local(id) if id == local) {
                (place.ty, e.ty) = (ty, ty);
                let found = std::mem::replace(&mut **value, Expr::error(span));
                **value = self.coerce(found, ty);
            }
        });
        code.insert(0, Stmt { kind: StmtKind::Let(local, None), span });
        let value = Expr::new(ExprKind::Local(local), ty, span);
        Expr::new(ExprKind::Block(code, Box::new(value)), ty, span)
    }

    fn common_type_of(&mut self, values: &[Expr], want: Option<Ty>, span: Span) -> Ty {
        let Some((first, rest)) = values.split_first() else {
            self.report(
                Diagnostic::error(span, "no case of this `switch` gives a value")
                    .help("write `case x -> value;`, or `yield value;` in a block"),
            );
            return Ty::ERROR;
        };
        let mut all = first.clone();
        for v in rest {
            if all.ty.is_error() || v.ty.is_error() {
                return Ty::ERROR;
            }
            let Some(ty) = self.common_type(&all, v, want) else {
                let (a, b) = (self.show(all.ty), self.show(v.ty));
                self.error(v.span, format!("the results have different types: `{a}` and `{b}`"));
                return Ty::ERROR;
            };
            if ty != all.ty {
                all = Expr::new(ExprKind::Local(LocalId(0)), ty, span);
            }
        }
        match all.ty {
            Ty::NULL => want.unwrap_or(Ty::OBJECT),
            ty => ty,
        }
    }

    fn switch(&mut self, s: &Switch, outcome: Option<Outcome>) -> (Vec<Stmt>, Option<Outcome>) {
        let gives_value = outcome.is_some();
        let value = self.expr(&s.subject, None);
        let value = self.as_string(value);
        let at = value.span;
        let (value, store) = self.once(value);
        let ty = value.ty;
        let mut code: Vec<Stmt> = store.into_iter().collect();
        let target = self.push_target(None, false);
        self.cx().targets.last_mut().unwrap().result = outcome;

        let is_old = |c: &Case| matches!(c.body, CaseBody::Old(_));
        let old = s.cases.iter().any(is_old);
        if let Some(c) = s.cases.iter().find(|c| old && !is_old(c)) {
            self.error(c.span, "a `switch` cannot mix `case x:` and `case x ->`");
        }
        let has_null = s.cases.iter().flat_map(|c| &c.labels).any(is_null);
        let mut labels = self.start_labels(value.clone());

        let entry = self.cx().flow.clone();
        let mut end = Flow { live: false, ..entry.clone() };
        let mut groups = Vec::new();
        // Groups in the old style share their variables.
        let names_before = self.env.names.clone();
        self.cx().scopes.push(Vec::new());
        for (i, case) in s.cases.iter().enumerate() {
            self.cx().flow = entry.clone();
            let mut names = Vec::new();
            self.labels(case, i, &mut labels, &mut names);
            if old {
                // Coming here directly skips the values of variables declared further up.
                let earlier: Vec<LocalId> =
                    self.cx().scopes.last().unwrap().iter().map(|(_, id)| *id).collect();
                self.cx().flow.unset.extend(earlier);
                let direct = std::mem::take(&mut self.cx().flow);
                self.cx().flow = end.join(direct);
            }
            groups.push(self.case_body(case, &names, gives_value));
            end = std::mem::take(&mut self.cx().flow);
        }
        let shared = self.cx().scopes.pop().unwrap();
        self.env.names = names_before;
        for (_, id) in shared {
            self.cx().locals[id.0 as usize].hoisted = true;
            code.push(Stmt { kind: StmtKind::Let(id, None), span: at });
        }

        let mut is_complete = labels.default.is_some();
        // Java only insists on all cases where it did from the start of these features.
        if !is_complete && (gives_value || labels.has_patterns || has_null) && !ty.is_error() {
            is_complete = true;
            let missing = if labels.is_broken { None } else { self.uncovered(&labels.rows, &[ty]) };
            if let Some(missing) = missing {
                let missing = missing.concat();
                let whole = self.show(ty);
                self.report(if missing == whole {
                    Diagnostic::error(at, format!("this `switch` does not cover every `{whole}`"))
                        .help("add `default` for all other values")
                } else {
                    Diagnostic::error(at, format!("this `switch` does not cover `{missing}`"))
                        .help("add a case for it, or `default` for all other values")
                });
            }
        }
        if gives_value && end.live && !s.cases.is_empty() {
            let last = s.cases.last().unwrap().span;
            self.report(
                Diagnostic::error(last, "this case can end without giving a value")
                    .help("end it with `yield value;`"),
            );
        }
        let t = self.cx().targets.pop().unwrap();
        let mut flow = end;
        if let Some(breaks) = t.breaks {
            flow = flow.join(breaks);
        }
        if !is_complete {
            flow = flow.join(entry);
        }
        self.cx().flow = flow;

        let is_ref = self.types.is_ref(ty) && !ty.is_error();
        let switch = ir::Switch {
            target,
            subject: labels.subject,
            required: (is_ref && !has_null).then_some(value),
            tests: labels.tests,
            default: labels.default,
            is_complete,
            groups,
        };
        code.push(Stmt { kind: StmtKind::Switch(Box::new(switch)), span: s.span });
        (code, t.result)
    }

    fn case_body(&mut self, case: &Case, names: &[(Sym, LocalId)], gives_value: bool) -> Vec<Stmt> {
        match &case.body {
            CaseBody::Old(stmts) => {
                self.bind(names);
                let group = self.stmts(stmts);
                // The variables of a pattern belong to this group alone.
                self.cx().scopes.last_mut().unwrap().retain(|n| !names.contains(n));
                group
            }
            CaseBody::Expr(e) => self.scoped(|c| {
                c.bind(names);
                let mut group = Vec::new();
                if gives_value {
                    c.give(e, &mut group);
                    return group;
                }
                if !super::call::is_statement(e) {
                    c.report(
                        Diagnostic::error(e.span, "this value is not used")
                            .help("to use the value of a `switch`, assign it: `x = switch (...) { ... };`"),
                    );
                }
                group.push(Stmt { kind: StmtKind::Expr(c.effect(e)), span: e.span });
                c.jump(None, true, e.span, &mut group);
                group
            }),
            CaseBody::Stmt(s) => {
                let mut group = self.body(s, names);
                if self.cx().flow.live && gives_value {
                    self.report(
                        Diagnostic::error(case.span, "this case can end without giving a value")
                            .help("end it with `yield value;`"),
                    );
                    self.cx().flow.live = false;
                }
                if self.cx().flow.live {
                    self.jump(None, true, s.span, &mut group);
                }
                group
            }
        }
    }

    /// `yield value;`, or the value after `->`.
    pub(crate) fn give(&mut self, e: &ast::Expr, out: &mut Vec<Stmt>) {
        let span = e.span;
        let Some(i) = self.cx().targets.iter().rposition(|t| t.result.is_some()) else {
            self.expr(e, None);
            self.report(
                Diagnostic::error(span, "`yield` only works in a `switch` that gives a value")
                    .help("use `return` to give a value back from a function"),
            );
            return;
        };
        let outcome = self.cx().targets[i].result.as_ref().unwrap();
        let (local, goal) = (outcome.local, outcome.goal);
        let mut value = match goal {
            Goal::Exactly(ty) => self.expr_to(e, ty),
            Goal::About(want) => self.expr(e, want),
            Goal::Argument => self.expr(e, None),
        };
        if value.ty == Ty::VOID {
            self.no_value(value.span, "this gives no value, but the `switch` needs one");
            value = Expr::error(span);
        }
        let kind = match value.as_const() {
            Some(c) => ExprKind::Const(c.clone()),
            None => ExprKind::Local(local),
        };
        let seen = Expr::new(kind, value.ty, span);
        self.cx().targets[i].result.as_mut().unwrap().values.push(seen);
        let ty = value.ty;
        let place = Expr::new(ExprKind::Local(local), ty, span);
        let store = Expr::new(ExprKind::Assign(Box::new(place), Box::new(value)), ty, span);
        out.push(Stmt { kind: StmtKind::Expr(store), span });
        self.jump_to(i, true, span, out);
    }

    // ----- labels -----

    fn start_labels(&mut self, value: Expr) -> Labels {
        let class = self.types.class_of(value.ty);
        let enumeration = class.filter(|c| self.class(*c).kind == ClassKind::Enum);
        let mut subject = self.unbox(value.clone());
        if let Some(c) = enumeration {
            // Constants of an enum are told apart by their position.
            if let Some((owner, i)) = self.find_field(c, Sym::new("ordinal")) {
                let span = value.span;
                subject = Expr::new(ExprKind::Field(Box::new(value.clone()), owner, i), Ty::INT, span);
            }
        }
        Labels {
            value,
            subject,
            enumeration,
            tests: Vec::new(),
            default: None,
            seen: Vec::new(),
            rows: Vec::new(),
            has_patterns: false,
            is_broken: false,
        }
    }

    /// Checks everything before the `:` or `->` of a case.
    fn labels(&mut self, case: &Case, group: usize, all: &mut Labels, names: &mut Vec<(Sym, LocalId)>) {
        let mut tests = Vec::new();
        let mut covers = Vec::new();
        for label in &case.labels {
            match label {
                CaseLabel::Default => {
                    if all.default.replace(group).is_some() {
                        self.error(case.span, "this `switch` already has a `default`");
                    }
                }
                CaseLabel::Pattern(p) => self.pattern_label(p, all, names, &mut tests, &mut covers),
                CaseLabel::Expr(e) => match self.type_label(e, all) {
                    Some(p) => self.pattern_label(&p, all, names, &mut tests, &mut covers),
                    None => self.constant_label(e, all, &mut tests, &mut covers),
                },
            }
        }
        if let Some(guard) = &case.guard {
            if case.labels.iter().any(|l| matches!(l, CaseLabel::Default)) {
                self.error(guard.span, "`default` takes everything that is left, so it cannot have a condition");
            }
            let (guard, found) = self.scoped(|c| {
                c.bind(names);
                c.condition(guard)
            });
            names.extend(found.if_true);
            if guard.as_const() != Some(&Const::Bool(true)) {
                covers.clear();
            }
            for test in &mut tests {
                let span = guard.span;
                let first = match test {
                    Test::If(e) => e.clone(),
                    Test::Is(c) => {
                        let c = Expr::constant(c.clone(), all.subject.ty, span);
                        self.make_binary(BinOp::Eq, all.subject.clone(), c, Ty::BOOL, span)
                    }
                };
                *test = Test::If(both(first, guard.clone(), span));
            }
        }
        all.rows.extend(covers.into_iter().map(|c| vec![c]));
        for test in tests {
            // Only this test can look at a `null`, so it comes before all others.
            let is_null = matches!(&test, Test::If(e) if is_null_test(e));
            let at = if is_null { 0 } else { all.tests.len() };
            all.tests.insert(at, (test, group));
        }
    }

    fn pattern_label(
        &mut self,
        p: &Pattern,
        all: &mut Labels,
        names: &mut Vec<(Sym, LocalId)>,
        tests: &mut Vec<Test>,
        covers: &mut Vec<Cover>,
    ) {
        all.has_patterns = true;
        let test = self.pattern(all.value.clone(), p, names, true);
        let is_error = test.ty.is_error();
        tests.push(Test::If(test));
        if is_error {
            all.is_broken = true;
            return;
        }
        let Some(cover) = self.coverage(p, all.value.ty) else { return };
        let (Pattern::Type { ty: TypeExpr { span, .. }, .. } | Pattern::Record { span, .. } | Pattern::Var(_, span, _)) = p;
        self.check_order(&cover, all, *span);
        covers.push(cover);
    }

    /// Reports a case that can never run, because one before it takes the same values.
    fn check_order(&mut self, cover: &Cover, all: &Labels, span: Span) {
        let is_covered = all.rows.iter().any(|row| match (&row[0], cover) {
            (Cover::Any, _) => true,
            (Cover::Class(a), Cover::Class(b) | Cover::Record(b, _) | Cover::Constant(b, _)) => self.is_subclass(*b, *a),
            _ => false,
        });
        if is_covered {
            self.report(
                Diagnostic::error(span, "this case can never run")
                    .help("a case before it takes the same values; move this one up"),
            );
        }
    }

    /// `case Circle ->` tests for a class without naming the value.
    fn type_label(&mut self, e: &ast::Expr, all: &Labels) -> Option<Pattern> {
        let class = self.types.class_of(all.value.ty)?;
        if all.enumeration.is_some() || class == ClassId::STRING || self.types.unboxed(all.value.ty).is_some() {
            return None;
        }
        fn path_of(e: &ast::Expr, path: &mut Vec<Sym>) -> bool {
            match &e.kind {
                Ast::Name(n) => path.push(*n),
                Ast::Field { base, name, .. } if path_of(base, path) => path.push(*name),
                _ => return false,
            }
            true
        }
        let mut path = Vec::new();
        if !path_of(e, &mut path) || !matches!(self.find_type(&path), Some(TypeName::Class(..))) {
            return None;
        }
        let kind = TypeExprKind::Named { path, args: Vec::new() };
        Some(Pattern::Type { ty: TypeExpr { kind, span: e.span }, name: None, is_final: false })
    }

    fn constant_label(&mut self, e: &ast::Expr, all: &mut Labels, tests: &mut Vec<Test>, covers: &mut Vec<Cover>) {
        let span = e.span;
        let e = strip_parens(e);
        if matches!(e.kind, Ast::Null) {
            let null = Expr::constant(Const::Null, Ty::NULL, span);
            tests.push(Test::If(self.binary_values(BinOp::Eq, all.value.clone(), null, span)));
            return;
        }
        let value;
        if let Some(c) = all.enumeration {
            let (Ast::Name(name) | Ast::Field { name, .. }) = &e.kind else {
                self.error(span, "expected the name of a constant");
                return;
            };
            let constants = self.class_template(c).ast.clone();
            let mut names = constants.constants.iter().map(|k| k.name);
            let Some(i) = names.position(|n| n == *name) else {
                if super::ask::is_mark(*name) {
                    self.suggest_constants(c);
                }
                let shown = self.class_template(c).name.clone();
                let mut d = Diagnostic::error(span, format!("`{shown}` has no constant `{name}`"));
                let names = constants.constants.iter().map(|k| k.name.as_str());
                if let Some(n) = closest(name.as_str(), names) {
                    d = d.help(format!("did you mean `{n}`?"));
                }
                self.report(d);
                all.is_broken = true;
                return;
            };
            self.note_use(e.span, constants.constants[i].span);
            value = Const::Int(i as i128);
            covers.push(Cover::Constant(c, i));
        } else {
            let found = self.expr_to(e, all.subject.ty);
            if found.ty.is_error() {
                all.is_broken = true;
                return;
            }
            if let Some((c, i)) = self.enum_constant_of(&found) {
                // One constant of an enum that implements the type of the value.
                let cover = Cover::Constant(c, i);
                self.check_order(&cover, all, span);
                covers.push(cover);
                all.has_patterns = true;
                tests.push(Test::If(self.binary_values(BinOp::Eq, all.value.clone(), found, span)));
                return;
            }
            let Some(c) = found.as_const() else {
                self.report(
                    Diagnostic::error(span, "a `case` needs a value that is known before the program runs")
                        .help("compare with `if`, or make this a `static final` field with a fixed value"),
                );
                return;
            };
            value = c.clone();
            if let Const::Bool(b) = value {
                covers.push(Cover::Truth(b));
            }
        }
        if all.rows.iter().any(|r| matches!(r[0], Cover::Any)) {
            self.check_order(&Cover::Any, all, span);
        }
        if let Some((_, first)) = all.seen.iter().find(|(c, _)| *c == value) {
            let first = *first;
            self.report(
                Diagnostic::error(span, "there is already a case for this value").note(first, "it is here"),
            );
        }
        all.seen.push((value.clone(), span));
        tests.push(Test::Is(value));
    }

    /// The enum and the position of a constant that an expression names.
    fn enum_constant_of(&mut self, e: &Expr) -> Option<(ClassId, usize)> {
        let mut e = e;
        while let ExprKind::Upcast(inner) = &e.kind {
            e = inner;
        }
        let ExprKind::Global(id) = e.kind else { return None };
        let class = self.types.class_of(e.ty).filter(|c| self.class(*c).kind == ClassKind::Enum)?;
        let name = self.globals[id.0 as usize].name.rsplit('.').next()?.to_string();
        let ast = &self.class_template(class).ast;
        ast.constants.iter().position(|c| c.name.as_str() == name).map(|i| (class, i))
    }

    // ----- finding missing cases -----

    fn coverage(&mut self, p: &Pattern, value: Ty) -> Option<Cover> {
        match p {
            Pattern::Var(..) => Some(Cover::Any),
            Pattern::Type { ty, name, .. } => {
                let (to, class) = self.pattern_type(ty, value, name.is_some());
                if to.is_error() || self.converts(value, to) {
                    return Some(Cover::Any);
                }
                class.map(Cover::Class)
            }
            Pattern::Record { ty, parts, .. } => {
                let (to, _) = self.pattern_type(ty, value, true);
                let record = self.types.class_of(to)?;
                let components = self.class_template(record).ast.components.clone();
                let mut covers = Vec::new();
                for (c, part) in components.iter().zip(parts) {
                    let (owner, i) = self.find_field(record, c.name)?;
                    let ty = self.class(owner).fields[i as usize].ty;
                    covers.push(self.coverage(part, ty)?);
                }
                Some(Cover::Record(record, covers))
            }
        }
    }

    /// Finds values of the given types that no row takes, and shows them as a pattern.
    fn uncovered(&mut self, rows: &[Vec<Cover>], types: &[Ty]) -> Option<Vec<String>> {
        let Some((&ty, rest)) = types.split_first() else {
            return if rows.is_empty() { Some(Vec::new()) } else { None };
        };
        let rest_of = |r: &Vec<Cover>, first: Cover| {
            let mut row = vec![first];
            row.extend_from_slice(&r[1..]);
            row
        };
        if rows.iter().all(|r| matches!(r[0], Cover::Any)) {
            let rows: Vec<Vec<Cover>> = rows.iter().map(|r| r[1..].to_vec()).collect();
            let mut missing = self.uncovered(&rows, rest)?;
            missing.insert(0, self.show(ty));
            return Some(missing);
        }
        if ty == Ty::BOOL {
            for b in [true, false] {
                let fits = |r: &&Vec<Cover>| matches!(r[0], Cover::Any) || matches!(r[0], Cover::Truth(t) if t == b);
                let rows: Vec<Vec<Cover>> = rows.iter().filter(fits).map(|r| r[1..].to_vec()).collect();
                if let Some(mut missing) = self.uncovered(&rows, rest) {
                    missing.insert(0, b.to_string());
                    return Some(missing);
                }
            }
            return None;
        }
        let class = self.types.class_of(ty);
        let Some(c) = class.filter(|_| self.types.unboxed(ty).is_none()) else {
            // Only cases that take everything help with numbers and arrays.
            let rows: Vec<_> = rows.iter().filter(|r| matches!(r[0], Cover::Any)).cloned().collect();
            return self.uncovered(&rows, types);
        };
        let ast = self.class_template(c).ast.clone();
        if ast.kind == ClassKind::Enum {
            for (i, constant) in ast.constants.iter().enumerate() {
                let mut left = Vec::new();
                for r in rows {
                    let fits = match &r[0] {
                        Cover::Any => true,
                        Cover::Constant(_, k) => *k == i,
                        Cover::Class(k) => self.is_subclass(c, *k),
                        _ => false,
                    };
                    if fits {
                        left.push(r[1..].to_vec());
                    }
                }
                if let Some(mut missing) = self.uncovered(&left, rest) {
                    missing.insert(0, constant.name.to_string());
                    return Some(missing);
                }
            }
            return None;
        }
        if let Some(parts) = self.sealed_parts(c) {
            for part in parts {
                let mut left = Vec::new();
                for r in rows {
                    match &r[0] {
                        Cover::Any => left.push(r.clone()),
                        Cover::Class(k) if self.is_subclass(part, *k) => left.push(rest_of(r, Cover::Any)),
                        Cover::Class(k) | Cover::Record(k, _) | Cover::Constant(k, _)
                            if self.is_subclass(*k, part) =>
                        {
                            left.push(r.clone());
                        }
                        _ => {}
                    }
                }
                let mut types = types.to_vec();
                types[0] = self.class(part).ty;
                if let Some(missing) = self.uncovered(&left, &types) {
                    return Some(missing);
                }
            }
            return None;
        }
        // One class: a record can be taken apart, others only as a whole.
        let is_record = ast.kind == ClassKind::Record;
        let mut fields = Vec::new();
        for component in ast.components.iter().filter(|_| is_record) {
            let (owner, i) = self.find_field(c, component.name)?;
            fields.push(self.class(owner).fields[i as usize].ty);
        }
        let mut left = Vec::new();
        for r in rows {
            let mut row = match &r[0] {
                Cover::Any => vec![Cover::Any; fields.len()],
                Cover::Class(k) if self.is_subclass(c, *k) => vec![Cover::Any; fields.len()],
                Cover::Record(k, parts) if *k == c => parts.clone(),
                _ => continue,
            };
            row.extend_from_slice(&r[1..]);
            left.push(row);
        }
        let count = fields.len();
        let shown: Vec<String> = fields.iter().map(|t| self.show(*t)).collect();
        fields.extend_from_slice(rest);
        let mut missing = self.uncovered(&left, &fields)?;
        let after = missing.split_off(count);
        let mut name = self.show(ty);
        if missing != shown {
            name = format!("{name}({})", missing.join(", "));
        }
        let mut all = vec![name];
        all.extend(after);
        Some(all)
    }

    /// The classes that extend a sealed one directly, if every object belongs to one of them.
    fn sealed_parts(&mut self, c: ClassId) -> Option<Vec<ClassId>> {
        let ast = &self.class_template(c).ast;
        if !ast.mods.is_sealed || !(ast.mods.is_abstract || ast.kind == ClassKind::Interface) {
            return None;
        }
        let (template, ty) = (self.class(c).template, self.class(c).ty);
        let mut parts = Vec::new();
        for i in 0..self.class_templates.len() {
            let id = ClassTemplateId(i as u32);
            let t = &self.class_templates[i];
            let raw = t.raw;
            if t.ast.parent.is_none() && t.ast.interfaces.is_empty() || !self.extends_directly(raw, template) {
                continue;
            }
            let outer = self.class(raw).outer;
            let part = self.infer_class(id, outer, ty).unwrap_or(raw);
            if part == raw || self.is_subclass(part, c) {
                parts.push(part);
            }
        }
        Some(parts)
    }

    pub(crate) fn extends_directly(&mut self, c: ClassId, parent: ClassTemplateId) -> bool {
        self.supertypes(c);
        let class = self.class(c);
        class.parent.iter().chain(&class.interfaces).any(|s| self.class(*s).template == parent)
    }
}

fn is_null(label: &CaseLabel) -> bool {
    matches!(label, CaseLabel::Expr(e) if matches!(strip_parens(e).kind, Ast::Null))
}

fn is_null_test(e: &Expr) -> bool {
    matches!(&e.kind, ExprKind::Binary(BinOp::Eq, _, r) if r.as_const() == Some(&Const::Null))
}

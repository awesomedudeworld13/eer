//! Chains of streams that become one loop. `Arrays.stream(a).filter(f).map(g).sum()` would create
//! an object for each step and ask them for one value after the other. Where the code shows the
//! whole chain and its lambdas, the loop is written out instead, and calls the lambdas directly:
//!
//!     for (int x : a) if (f(x)) sum += g(x);
//!
//! The order in which everything runs stays the same. What is not known here, such as `sorted()`,
//! gives its values as before, and the loop starts behind it.

use super::*;
use crate::ast::BinOp;
use crate::ir::{Callee, Const, Expr, ExprKind, New, Stmt, StmtKind, TargetId, UnOp};

/// A lambda in a chain: the code that creates it, and the function that it runs.
struct Function {
    object: Expr,
    func: FuncId,
}

enum Step {
    Filter(Function),
    Map(Function, Ty),
    /// Only another type, as in `boxed()`.
    Convert(Ty),
    Peek(Function),
    TakeWhile(Function),
    /// Only so many values, or all but the first ones.
    Limit(Expr),
    Skip(Expr),
    /// Each value once. It is `None` until the set for it exists.
    Distinct(Option<Expr>),
}

impl Step {
    /// Whether fewer values may come out than go in.
    fn leaves_out(&self) -> bool {
        use Step::*;
        matches!(self, Filter(_) | TakeWhile(_) | Limit(_) | Skip(_) | Distinct(_))
    }
}

/// Where the values come from.
enum Start {
    Array(Expr),
    /// The numbers from one to another, with or without the last one.
    Range(Expr, Expr, bool),
    Collection(Expr),
    /// A stream that the library runs.
    Stream(Expr),
}

/// What the loop does with each value.
enum End {
    /// Something of the class `Streams` collects the values: how to create it, and which of its
    /// methods gives the result.
    Collect(&'static str, &'static str),
    Count,
    Each(Function),
    /// Looks for a value for which the function gives the first; the result is then the second.
    Search(Function, bool, bool),
    Reduce(Expr, Function),
    ReduceAll(Function),
    /// Something that `Collectors` describes.
    Collector(Expr),
    First,
}

impl<'a> Checker<'a> {
    /// Turns a call that ends a chain of streams into a loop, if possible.
    pub(crate) fn fuse(&mut self, call: Expr) -> Expr {
        self.fused(&call).unwrap_or(call)
    }

    fn fused(&mut self, call: &Expr) -> Option<Expr> {
        let (class, name, args) = self.stream_call(call)?;
        let of = self.stream_of(args.first()?.ty)?;
        let collect = |how, result| Some(End::Collect(how, result));
        let numbers = match class {
            "IntStream" => "ints",
            "LongStream" => "longs",
            "DoubleStream" => "doubles",
            _ => "",
        };
        let end = match (name, &args[1..]) {
            ("sum", []) => collect(numbers, "sum"),
            ("average", []) => collect(numbers, "average"),
            ("min", []) => collect(numbers, "min"),
            ("max", []) => collect(numbers, "max"),
            ("collect", [how]) => match self.stream_call(how) {
                Some(("Collectors", "toList", [])) => collect("gather", "toOwnList"),
                _ => Some(End::Collector(how.clone())),
            },
            ("toList", []) => collect("gather", "toList"),
            ("toArray", []) if !numbers.is_empty() => collect("gather", "toArray"),
            ("count", []) => Some(End::Count),
            ("findFirst" | "findAny", []) => Some(End::First),
            ("forEach" | "forEachOrdered", [f]) => Some(End::Each(self.known_function(f)?)),
            ("anyMatch", [f]) => Some(End::Search(self.known_function(f)?, true, true)),
            ("noneMatch", [f]) => Some(End::Search(self.known_function(f)?, true, false)),
            ("allMatch", [f]) => Some(End::Search(self.known_function(f)?, false, false)),
            ("reduce", [start, f]) => Some(End::Reduce(start.clone(), self.known_function(f)?)),
            ("reduce", [f]) => Some(End::ReduceAll(self.known_function(f)?)),
            _ => None,
        }?;
        let mut steps = Vec::new();
        let start = self.unfold(&args[0], &mut steps)?;
        steps.reverse();
        // If it is known how many values there are, `count()` does not run the chain.
        let is_known = |s: &Step| !s.leaves_out() || matches!(s, Step::Limit(_) | Step::Skip(_));
        if matches!(end, End::Count) && steps.iter().all(is_known) {
            return None;
        }
        // Nothing to gain.
        if matches!(start, Start::Stream(_)) && steps.is_empty() {
            return None;
        }
        self.loop_over(start, steps, end, of, call)
    }

    /// The class, the name and the arguments, if this calls a function of the library for streams.
    fn stream_call<'e>(&self, e: &'e Expr) -> Option<(&'static str, &'static str, &'e [Expr])> {
        let ExprKind::Call(Callee::Func(f) | Callee::Virtual(f), args) = &e.kind else { return None };
        let func = &self.funcs[f.0 as usize];
        if !func.is_std {
            return None;
        }
        let (class, name) = func.name.split_once('.')?;
        let classes = ["IntStream", "LongStream", "DoubleStream", "Stream", "Arrays", "Collection", "Collectors"];
        let class = classes.into_iter().find(|c| *c == class)?;
        Some((class, Sym::new(name).as_str(), args))
    }

    /// The type of the values of a stream.
    fn stream_of(&self, ty: Ty) -> Option<Ty> {
        let class = self.class(self.types.class_of(ty)?);
        let of = match class.name.split('<').next()? {
            "IntStream" => Ty::INT,
            "LongStream" => Ty::LONG,
            "DoubleStream" => Ty::DOUBLE,
            "Stream" => *class.args.first()?,
            _ => return None,
        };
        (!self.types.is_open(of) && !self.types.is_any(of)).then_some(of)
    }

    fn known_function(&self, e: &Expr) -> Option<Function> {
        let mut object = e;
        while let ExprKind::Upcast(inner) = &object.kind {
            object = inner;
        }
        let ExprKind::New(new) = &object.kind else { return None };
        let New { class, .. } = **new;
        Some(Function { object: object.clone(), func: self.class(class).lambda? })
    }

    /// Takes a chain apart, from its end to its start.
    fn unfold(&mut self, e: &Expr, steps: &mut Vec<Step>) -> Option<Start> {
        let (class, name, args) = self.stream_call(e)?;
        let step = match (class, name, args) {
            ("Collection", "stream", [items]) if !self.has_own_streams() => {
                return Some(Start::Collection(items.clone()));
            }
            ("Arrays", "stream", [array]) => return Some(Start::Array(array.clone())),
            ("IntStream" | "LongStream" | "DoubleStream" | "Stream", "of", [array])
                if self.types.elem(array.ty).is_some() =>
            {
                return Some(Start::Array(array.clone()));
            }
            ("IntStream" | "LongStream", "range", [from, to]) => {
                return Some(Start::Range(from.clone(), to.clone(), false));
            }
            ("IntStream", "rangeClosed", [from, to]) => {
                return Some(Start::Range(from.clone(), to.clone(), true));
            }
            (_, "filter", [_, f]) => self.known_function(f).map(Step::Filter),
            (_, "peek", [_, f]) => self.known_function(f).map(Step::Peek),
            (_, "limit", [_, n]) => Some(Step::Limit(n.clone())),
            (_, "skip", [_, n]) => Some(Step::Skip(n.clone())),
            (_, "distinct", [_]) => Some(Step::Distinct(None)),
            (_, "takeWhile", [_, f]) => self.known_function(f).map(Step::TakeWhile),
            (_, "map" | "mapToInt" | "mapToLong" | "mapToDouble" | "mapToObj", [_, f]) => {
                let to = self.stream_of(e.ty)?;
                self.known_function(f).map(|f| Step::Map(f, to))
            }
            (_, "boxed" | "asLongStream" | "asDoubleStream", [_]) => self.stream_of(e.ty).map(Step::Convert),
            _ => None,
        };
        match step {
            Some(step) => {
                self.stream_of(args[0].ty)?;
                steps.push(step);
                self.unfold(&args[0], steps)
            }
            None => self.is_one_thread(e).then(|| Start::Stream(e.clone())),
        }
    }

    /// Whether a chain is known not to be parallel.
    fn is_one_thread(&self, e: &Expr) -> bool {
        let Some((class, name, args)) = self.stream_call(e) else { return false };
        match (class, name) {
            ("Collection", "stream") => !self.has_own_streams(),
            ("Arrays", "stream") => true,
            (_, "of" | "range" | "rangeClosed" | "iterate" | "generate" | "empty" | "ofNullable") => true,
            (_, "parallel" | "concat" | "onClose") => false,
            _ => args.first().is_some_and(|a| self.is_one_thread(a)),
        }
    }

    /// Whether the program has a method `stream()`, which may take the place of the usual one.
    fn has_own_streams(&self) -> bool {
        // The accessor of a record is not in the tokens.
        let name = Sym::new("stream");
        self.own_stream || self.templates.iter().any(|t| t.owner.is_some() && t.env.file != STD && t.ast.name == name)
    }

    /// Gets ready to go through a collection: what tells whether there is another value, and what
    /// gives it. The most common kind of list is read without an iterator.
    pub(crate) fn walk(&mut self, items: Expr, code: &mut Vec<Stmt>) -> (Expr, Expr) {
        let steps = match self.own_iterator {
            true => None,
            false => self.list_steps(&items, code),
        };
        let steps = match steps {
            Some(steps) => self.store_changing("steps", steps, code),
            None => {
                let iterator = self.call_plain(items, "iterator");
                self.store("iterator", iterator, code)
            }
        };
        (self.call_plain(steps.clone(), "hasNext"), self.call_plain(steps, "next"))
    }

    /// `ArrayList.steps(list, null)` if it is such a list, or else `ArrayList.steps(null, iterator)`.
    fn list_steps(&mut self, items: &Expr, code: &mut Vec<Stmt>) -> Option<Expr> {
        let class = self.class_for(items.ty)?;
        let iterable = self.super_instance(class, self.special.iterable?)?;
        let of = *self.class(iterable).args.first()?;
        if self.types.is_open(of) || self.types.is_any(of) {
            return None;
        }
        let holder = *self.files[STD].classes.get(&Sym::new("ArrayList"))?;
        let holder = self.class_templates[holder.0 as usize].raw;
        let m = *self.methods_named(holder, Sym::new("steps")).first()?;
        let sig = self.signature(m);
        let known = [Some(of)];
        let (list, iterator) = (self.subst(sig.params[0], &known), self.subst(sig.params[1], &known));
        let ret = self.subst(sig.ret, &known);
        let list_class = self.types.class_of(list)?;
        if !self.is_subclass(list_class, class) {
            return None;
        }
        let span = items.span;
        let items = self.store("items", items.clone(), code);
        let test = Expr::new(ExprKind::InstanceOf(Box::new(items.clone()), list_class), Ty::BOOL, span);
        let is_list = self.store("isList", test, code);
        let nothing = |ty| Box::new(Expr::constant(Const::Null, ty, span));
        let known_list = Expr::new(ExprKind::Downcast(Box::new(items.clone())), list, span);
        let direct = ExprKind::Cond(Box::new(is_list.clone()), Box::new(known_list), nothing(list));
        let direct = Expr::new(direct, list, span);
        let other = self.call_plain(items, "iterator");
        let other = self.upcast(other, iterator);
        let other = ExprKind::Cond(Box::new(is_list), nothing(iterator), Box::new(other));
        let other = Expr::new(other, iterator, span);
        let f = self.instance(m, vec![of]);
        Some(Expr::new(ExprKind::Call(Callee::Func(f), vec![direct, other]), ret, span))
    }

    // ----- the loop -----

    fn loop_over(&mut self, start: Start, steps: Vec<Step>, end: End, of: Ty, call: &Expr) -> Option<Expr> {
        let span = call.span;
        let mut code = Vec::new();
        let is_whole = !steps.iter().any(Step::leaves_out);
        let no_size = Expr::constant(Const::Int(0), Ty::INT, span);
        let mut size = no_size.clone();

        // In the order in which the calls would run.
        let start = match start {
            Start::Array(array) => {
                let array = self.store("array", array, &mut code);
                let count = Expr::new(ExprKind::ArrayLength(Box::new(array.clone())), Ty::INT, span);
                let count = self.store("count", count, &mut code);
                size = count.clone();
                Start::Range(array, count, false)
            }
            Start::Range(from, to, is_closed) => {
                // The last number may be the largest one there is.
                let ty = if is_closed { Ty::LONG } else { from.ty };
                let from = self.cast_number(from, ty);
                let from = self.store("from", from, &mut code);
                let to = self.cast_number(to, ty);
                let to = self.store("to", to, &mut code);
                Start::Range(from, to, is_closed)
            }
            Start::Collection(items) => Start::Collection(self.store("items", items, &mut code)),
            Start::Stream(stream) => Start::Stream(self.store("stream", stream, &mut code)),
        };
        let mut now = match &start {
            Start::Range(from, _, is_closed) => match self.types.elem(from.ty) {
                Some(elem) => elem,
                None if *is_closed => Ty::INT,
                None => from.ty,
            },
            Start::Collection(items) => {
                let class = self.class_for(items.ty)?;
                let iterable = self.super_instance(class, self.special.iterable?)?;
                *self.class(iterable).args.first()?
            }
            Start::Stream(stream) => self.stream_of(stream.ty)?,
            Start::Array(_) => unreachable!("it is a range of positions now"),
        };
        let mut limits = Vec::new();
        let mut ready = Vec::new();
        for s in steps {
            ready.push(match s {
                Step::Filter(f) => Step::Filter(self.ready(f, &mut code)),
                Step::Map(f, ty) => {
                    now = ty;
                    Step::Map(self.ready(f, &mut code), ty)
                }
                Step::Peek(f) => Step::Peek(self.ready(f, &mut code)),
                Step::TakeWhile(f) => Step::TakeWhile(self.ready(f, &mut code)),
                Step::Convert(ty) => {
                    now = ty;
                    Step::Convert(ty)
                }
                Step::Limit(n) => {
                    let n = self.stream_helper("positive", Vec::new(), vec![n], span)?;
                    let n = self.store_changing("limit", n, &mut code);
                    limits.push(n.clone());
                    Step::Limit(n)
                }
                Step::Skip(n) => {
                    let n = self.stream_helper("positive", Vec::new(), vec![n], span)?;
                    Step::Skip(self.store_changing("skip", n, &mut code))
                }
                Step::Distinct(_) => {
                    let seen = self.stream_helper("seen", vec![now], Vec::new(), span)?;
                    Step::Distinct(Some(self.store("seen", seen, &mut code)))
                }
            });
        }
        let steps = ready;
        let target = self.new_target();
        let yes = |b| Expr::constant(Const::Bool(b), Ty::BOOL, span);

        // What the end keeps between the rounds, what it does in each, and the result.
        let mut state = Vec::new();
        let (last, result) = match end {
            End::Collect(how, result) => {
                let args = match how {
                    "gather" => vec![if is_whole { size } else { no_size }],
                    _ => Vec::new(),
                };
                let of = if how == "gather" { vec![of] } else { Vec::new() };
                let made = self.stream_helper(how, of, args, span)?;
                let all = self.store_changing("all", made, &mut state);
                (Last::Add(all.clone()), self.call_plain(all, result))
            }
            End::Count => {
                let n = self.store_changing("n", Expr::constant(Const::Int(0), Ty::LONG, span), &mut state);
                (Last::Count(n.clone()), n)
            }
            End::Each(f) => {
                let f = self.ready(f, &mut code);
                (Last::Each(f), Expr::constant(Const::Null, Ty::VOID, span))
            }
            End::Search(f, wanted, found) => {
                let f = self.ready(f, &mut code);
                let result = self.store_changing("result", yes(!found), &mut state);
                (Last::Search(f, wanted, result.clone(), yes(found)), result)
            }
            End::Reduce(first, f) => {
                let first = self.coerce(first, of);
                let result = self.store_changing("result", first, &mut code);
                let f = self.ready(f, &mut code);
                (Last::Reduce(f, result.clone()), result)
            }
            End::Collector(how) => {
                let class = self.types.class_of(how.ty)?;
                let [takes, all, _] = self.class(class).args[..] else { return None };
                if [takes, all, call.ty].iter().any(|t| self.types.is_open(*t) || self.types.is_any(*t)) {
                    return None;
                }
                let how = self.store("how", how, &mut code);
                let make = self.call_plain(how.clone(), "supplier");
                let made = self.call_plain(make, "get");
                let made = self.store("all", made, &mut code);
                let add = self.call_plain(how.clone(), "accumulator");
                let add = self.store("add", add, &mut code);
                let finish = self.call_plain(how, "finisher");
                let result = self.call_known(finish, "apply", vec![made.clone()]);
                (Last::Accept(add, made, takes), result)
            }
            End::ReduceAll(_) | End::First => {
                let zero = match of {
                    Ty::BOOL => Const::Bool(false),
                    ty if ty.is_floating() => Const::Float(0.0),
                    ty if ty.is_prim() => Const::Int(0),
                    ty if self.types.class_of(ty).is_some() && !self.types.is_struct(ty) => Const::Null,
                    ty if self.types.elem(ty).is_some() => Const::Null,
                    _ => return None,
                };
                let f = match end {
                    End::ReduceAll(f) => Some(self.ready(f, &mut code)),
                    _ => None,
                };
                let found = self.store_changing("found", yes(false), &mut state);
                let result = self.store_changing("result", Expr::constant(zero, of, span), &mut state);
                let (how, args) = match of {
                    Ty::INT => ("maybeInt", Vec::new()),
                    Ty::LONG => ("maybeLong", Vec::new()),
                    Ty::DOUBLE => ("maybeDouble", Vec::new()),
                    _ => ("maybe", vec![of]),
                };
                let maybe = self.stream_helper(how, args, vec![found.clone(), result.clone()], span)?;
                (Last::Maybe(f, found, result), maybe)
            }
        };
        if result.ty.is_error() || (call.ty != Ty::VOID && result.ty != call.ty) {
            return None;
        }
        code.extend(state);

        // The loop itself.
        let one = |ty| Expr::constant(Const::Int(1), ty, span);
        let mut body = Vec::new();
        let (cond, step, value) = match start {
            Start::Array(_) => unreachable!("it is a range of positions now"),
            Start::Range(from, to, is_closed) => {
                let is_array = self.types.elem(from.ty).is_some();
                let first = if is_array { Expr::constant(Const::Int(0), Ty::INT, span) } else { from.clone() };
                let ty = first.ty;
                let i = self.store_changing("i", first, &mut code);
                let op = if is_closed { BinOp::Le } else { BinOp::Lt };
                let cond = self.make_binary(op, i.clone(), to, Ty::BOOL, span);
                let step = add_to(&i, one(ty));
                let value = match self.types.elem(from.ty) {
                    Some(elem) => Expr::new(ExprKind::Index(Box::new(from), Box::new(i)), elem, span),
                    None if is_closed => self.cast_number(i, Ty::INT),
                    None => i,
                };
                (cond, vec![step], value)
            }
            Start::Collection(items) => {
                let (cond, value) = self.walk(items, &mut code);
                (cond, Vec::new(), value)
            }
            Start::Stream(stream) => {
                let from = self.stream_of(stream.ty)?;
                let source = self.call_plain(stream, "take");
                let source = self.store("source", source, &mut code);
                let class = self.types.class_of(source.ty)?;
                let (owner, field) = self.find_field(class, Sym::new("value"))?;
                let cond = self.call_plain(source.clone(), "next");
                (cond, Vec::new(), Expr::new(ExprKind::Field(Box::new(source), owner, field), from, span))
            }
        };
        if cond.ty.is_error() || value.ty.is_error() {
            return None;
        }
        // Once a limit is reached, nothing asks for another value.
        let mut cond = cond;
        for n in limits {
            let zero = Expr::constant(Const::Int(0), Ty::LONG, span);
            let more = self.make_binary(BinOp::Gt, n, zero, Ty::BOOL, span);
            cond = Expr::new(ExprKind::And(Box::new(more), Box::new(cond)), Ty::BOOL, span);
        }
        let value = self.store("x", value, &mut body);
        self.pass_on(&steps, value, target, &last, &mut body);
        let kind = StmtKind::Loop { target, cond: Some(cond), test_first: true, step, body, fresh: Vec::new() };
        code.push(Stmt { kind, span });
        if call.ty == Ty::VOID {
            return Some(Expr::new(ExprKind::Block(code, Box::new(yes(true))), Ty::VOID, span));
        }
        Some(Expr::new(ExprKind::Block(code, Box::new(result)), call.ty, span))
    }

    /// The code for one value: the steps that it goes through, and then the end.
    fn pass_on(&mut self, steps: &[Step], x: Expr, target: TargetId, last: &Last, out: &mut Vec<Stmt>) {
        let span = x.span;
        let stop = || Stmt { kind: StmtKind::Break(target), span };
        let run = |e| Stmt { kind: StmtKind::Expr(e), span };
        let Some((step, rest)) = steps.split_first() else {
            match last {
                Last::Add(all) => {
                    let add = self.call_known(all.clone(), "add", vec![x]);
                    out.push(run(add));
                }
                Last::Accept(add, all, takes) => {
                    let x = self.coerce(x, *takes);
                    let call = self.call_known(add.clone(), "accept", vec![all.clone(), x]);
                    out.push(run(call));
                }
                Last::Count(n) => {
                    out.push(run(add_to(n, Expr::constant(Const::Int(1), Ty::LONG, span))));
                }
                Last::Each(f) => {
                    let call = self.call_ready(f, vec![x]);
                    out.push(run(call));
                }
                Last::Search(f, wanted, result, found) => {
                    let mut test = self.call_ready(f, vec![x]);
                    if !wanted {
                        test = self.make_unary(UnOp::Not, test, span);
                    }
                    let kind = StmtKind::If(test, vec![run(set(result, found.clone())), stop()], Vec::new());
                    out.push(Stmt { kind, span });
                }
                Last::Reduce(f, result) => {
                    let call = self.call_ready(f, vec![result.clone(), x]);
                    let call = self.coerce(call, result.ty);
                    out.push(run(set(result, call)));
                }
                Last::Maybe(f, found, result) => {
                    let yes = Expr::constant(Const::Bool(true), Ty::BOOL, span);
                    let mut first = vec![run(set(result, x.clone())), run(set(found, yes))];
                    let Some(f) = f else {
                        first.push(stop());
                        out.extend(first);
                        return;
                    };
                    let call = self.call_ready(f, vec![result.clone(), x]);
                    let call = self.coerce(call, result.ty);
                    out.push(Stmt { kind: StmtKind::If(found.clone(), vec![run(set(result, call))], first), span });
                }
            }
            return;
        };
        match step {
            Step::Filter(f) => {
                let test = self.call_ready(f, vec![x.clone()]);
                let mut inner = Vec::new();
                self.pass_on(rest, x, target, last, &mut inner);
                out.push(Stmt { kind: StmtKind::If(test, inner, Vec::new()), span });
            }
            Step::Distinct(seen) => {
                let seen = seen.clone().expect("the set was created before the loop");
                let test = self.call_known(seen, "add", vec![x.clone()]);
                let mut inner = Vec::new();
                self.pass_on(rest, x, target, last, &mut inner);
                out.push(Stmt { kind: StmtKind::If(test, inner, Vec::new()), span });
            }
            Step::Limit(n) => {
                out.push(run(add_to(n, Expr::constant(Const::Int(-1), Ty::LONG, span))));
                self.pass_on(rest, x, target, last, out);
            }
            Step::Skip(n) => {
                let zero = Expr::constant(Const::Int(0), Ty::LONG, span);
                let test = self.make_binary(BinOp::Gt, n.clone(), zero, Ty::BOOL, span);
                let less = run(add_to(n, Expr::constant(Const::Int(-1), Ty::LONG, span)));
                let mut inner = Vec::new();
                self.pass_on(rest, x, target, last, &mut inner);
                out.push(Stmt { kind: StmtKind::If(test, vec![less], inner), span });
            }
            Step::TakeWhile(f) => {
                let test = self.call_ready(f, vec![x.clone()]);
                let test = self.make_unary(UnOp::Not, test, span);
                out.push(Stmt { kind: StmtKind::If(test, vec![stop()], Vec::new()), span });
                self.pass_on(rest, x, target, last, out);
            }
            Step::Peek(f) => {
                let call = self.call_ready(f, vec![x.clone()]);
                out.push(run(call));
                self.pass_on(rest, x, target, last, out);
            }
            Step::Map(f, ty) => {
                let value = self.call_ready(f, vec![x]);
                let value = self.coerce(value, *ty);
                let value = self.store("x", value, out);
                self.pass_on(rest, value, target, last, out);
            }
            Step::Convert(ty) => {
                let value = self.coerce(x, *ty);
                let value = self.store("x", value, out);
                self.pass_on(rest, value, target, last, out);
            }
        }
    }

    // ----- helpers -----

    fn store(&mut self, name: &str, value: Expr, out: &mut Vec<Stmt>) -> Expr {
        let (ty, span) = (value.ty, value.span);
        let id = self.new_local(Sym::new(name), ty, true, span);
        out.push(Stmt { kind: StmtKind::Let(id, Some(value)), span });
        Expr::new(ExprKind::Local(id), ty, span)
    }

    fn store_changing(&mut self, name: &str, value: Expr, out: &mut Vec<Stmt>) -> Expr {
        let e = self.store(name, value, out);
        let ExprKind::Local(id) = e.kind else { unreachable!("it was just stored") };
        self.cx().locals[id.0 as usize].mutated = true;
        e
    }

    /// Creates the object of a lambda.
    fn ready(&mut self, f: Function, out: &mut Vec<Stmt>) -> Function {
        Function { object: self.store("f", f.object, out), func: f.func }
    }

    fn call_ready(&mut self, f: &Function, args: Vec<Expr>) -> Expr {
        let func = &self.funcs[f.func.0 as usize];
        let (params, ret) = (func.params.clone(), func.ret);
        let span = args[0].span;
        let mut all = vec![self.upcast(f.object.clone(), params[0])];
        for (arg, ty) in args.into_iter().zip(&params[1..]) {
            all.push(self.coerce(arg, *ty));
        }
        Expr::new(ExprKind::Call(Callee::Func(f.func), all), ret, span)
    }

    /// Calls a static method of the class `Streams`.
    fn stream_helper(&mut self, name: &str, type_args: Vec<Ty>, args: Vec<Expr>, span: Span) -> Option<Expr> {
        let holder = *self.files[STD].classes.get(&Sym::new("Streams"))?;
        let holder = self.class_templates[holder.0 as usize].raw;
        let m = *self.methods_named(holder, Sym::new(name)).first()?;
        let known: Vec<Option<Ty>> = type_args.iter().copied().map(Some).collect();
        let ret = self.signature(m).ret;
        let ret = self.subst(ret, &known);
        let f = self.instance(m, type_args);
        Some(Expr::new(ExprKind::Call(Callee::Func(f), args), ret, span))
    }
}

/// An `End` that is ready for the loop.
enum Last {
    Add(Expr),
    /// What takes the values, what it adds them to, and the type that it takes.
    Accept(Expr, Expr, Ty),
    Count(Expr),
    Each(Function),
    Search(Function, bool, Expr, Expr),
    Reduce(Function, Expr),
    /// `found` and the value. Without a function, the first value is enough.
    Maybe(Option<Function>, Expr, Expr),
}

fn set(place: &Expr, value: Expr) -> Expr {
    let ty = place.ty;
    Expr::new(ExprKind::Assign(Box::new(place.clone()), Box::new(value)), ty, place.span)
}

fn add_to(place: &Expr, value: Expr) -> Expr {
    let ty = place.ty;
    let kind = ExprKind::OpAssign {
        op: BinOp::Add,
        place: Box::new(place.clone()),
        value: Box::new(value),
        compute: ty,
        old: false,
    };
    Expr::new(kind, ty, place.span)
}

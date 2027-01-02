//! Chains of streams that become one loop. `Arrays.stream(a).filter(f).map(g).sum()` would create
//! an object for each step and ask them for one value after the other. Where the code shows the
//! whole chain and its lambdas, the loop is written out instead, and calls the lambdas directly:
//!
//!     for (int x : a) if (f(x)) sum += g(x);
//!
//! The order in which everything runs stays the same. What is not known here, such as `sorted()`,
//! gives its values as before, and the loop starts behind it.
//!
//! In Eer, `a.filter(f).map(g).sum()` needs no stream: `filter` gives an array or a list. Only what
//! the last step gives is ever created, if the code shows the whole chain. Until that last step is
//! known, each one is turned into a loop of its own, and `Chain` remembers what it came from.

use super::*;
use crate::ast::BinOp;
use crate::ir::{Callee, Const, Expr, ExprKind, LocalId, New, Stmt, StmtKind, TargetId, UnOp};

/// The name of the position in an expression with `each`.
pub(crate) const EACH_PLACE: &str = "each place";

/// The hidden name for a list in an expression with `each`.
pub(crate) fn each_name(list: Sym) -> String {
    format!("each {list}")
}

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
    /// The cells around another one.
    Around(Expr),
    /// A stream that the library runs.
    Stream(Expr),
}

/// What the loop does with each value.
enum End {
    /// Something of the class `Streams` collects the values: how to create it, and which of its
    /// methods gives the result.
    Collect(&'static str, &'static str),
    /// The number of values as a `long`, or else as an `int`.
    Count(bool),
    Each(Function),
    /// Looks for a value for which the function gives the first; the result is then the second.
    Search(Function, bool, bool),
    Reduce(Expr, Function),
    ReduceAll(Function),
    /// Something that `Collectors` describes.
    Collector(Expr),
    First,
    /// The first value, or `null`.
    FirstOrNull,
}

/// Where the value of a variable comes from that the compiler made for a chain.
#[derive(Clone)]
pub(crate) struct Chain {
    pub(crate) local: LocalId,
    from: Expr,
    /// The variable is the first one of a loop, and not one that holds the items themselves.
    is_loop: bool,
    /// Whether a loop has taken its place, so that nothing needs the variable any more.
    is_replaced: bool,
}

/// What became of an expression with `each`.
#[derive(Clone)]
pub(crate) struct Each {
    /// The first variable for it.
    local: LocalId,
    /// The variables that hold its lists.
    before: Vec<Stmt>,
    /// The chain behind it.
    items: Expr,
}

impl<'a> Checker<'a> {
    /// `each a * each b`: the lists `a` and `b`, and what to do with the items at one position. If an
    /// editor asks about it, it is only checked for one item.
    pub(crate) fn each(&mut self, lists: &[(Sym, Span)], body: &ast::Expr, is_asked: bool, want: Option<Ty>, span: Span) -> Expr {
        use super::call::node;
        use ast::ExprKind as Ast;
        let is_unused = std::mem::take(&mut self.is_unused);
        let name = |n: &str, span| node(Ast::Name(Sym::new(n)), span);
        // What the program does not contain has no place in it that an editor could ask about.
        let hidden = |n: &str| node(Ast::Name(Sym::new(n)), Span { hi: span.lo, ..span });
        let arg = |value| ast::Arg { name: None, value };
        let call = |callee, args| node(Ast::Call { callee: Box::new(callee), type_args: Vec::new(), args }, span);
        let field = |base, n: &str| node(Ast::Field { base: Box::new(base), name: Sym::new(n), name_span: Span { hi: span.lo, ..span } }, span);
        let mut before = Vec::new();
        self.scoped(|c| {
            let mut is_list = false;
            for (i, (list, at)) in lists.iter().enumerate() {
                let mut value = c.expr(&node(Ast::Name(*list), *at), None);
                if value.ty.is_error() {
                    return value;
                }
                if c.types.elem(value.ty).is_none() {
                    if c.item_of(value.ty).is_none() {
                        let shown = c.show(value.ty);
                        let d = Diagnostic::error(*at, format!("`each` needs a list or an array, but `{list}` is `{shown}`"));
                        c.report(d);
                        return Expr::error(span);
                    }
                    is_list |= i == 0;
                    value = c.scoped(|c| {
                        c.name_value("each items", value);
                        c.expr(&call(hidden("$eachItems"), vec![arg(name("each items", *at))]), None)
                    });
                }
                let value = c.store("list", value, &mut before);
                let is_array = c.types.elem(value.ty).is_some();
                let ExprKind::Local(id) = value.kind else { unreachable!("it was just stored") };
                c.cx().scopes.last_mut().unwrap().push((Sym::new(&each_name(*list)), id));
                let there = name(&each_name(*list), *at);
                let size = match is_array {
                    true => field(there, "length"),
                    false => call(field(there, "size"), Vec::new()),
                };
                let size = c.expr(&size, None);
                if i == 0 {
                    let size = c.store("size", size, &mut before);
                    c.name_value("each size", size);
                } else {
                    c.name_value("each other", size);
                    let text = |s: Sym| arg(node(Ast::Str(s.as_str().into()), span));
                    let sizes = vec![arg(name("each size", span)), arg(name("each other", span)), text(lists[0].0), text(*list)];
                    let check = c.expr(&call(hidden("$eachSame"), sizes), None);
                    before.push(Stmt { kind: StmtKind::Expr(check), span });
                }
            }
            if is_asked {
                c.name_value(EACH_PLACE, Expr::constant(Const::Int(0), Ty::INT, span));
                return c.expr(body, None);
            }
            let place = ast::Param {
                name: Sym::new(EACH_PLACE),
                span,
                ty: None,
                default: None,
                variadic: false,
                is_final: true,
                by_ref: false,
            };
            let f = ast::Lambda { params: vec![place], body: ast::LambdaBody::Expr(body.clone()) };
            let f = arg(node(Ast::Lambda(Rc::new(f)), span));
            let range = call(field(hidden("Globals"), "range"), vec![arg(name("each size", span))]);
            if is_unused {
                let loop_ = c.expr(&call(hidden("$eachDo"), vec![arg(range), f]), None);
                return super::call::after(std::mem::take(&mut before), loop_);
            }
            // The type that is asked for decides, and otherwise the first list.
            let of = want.and_then(|w| c.item_of(w));
            if let Some(w) = want.filter(|_| of.is_some()) {
                is_list = c.types.elem(w).is_none();
            }
            let array = of.map(|of| c.types.array(of));
            let items = c.expr(&call(field(range, "map"), vec![f]), array);
            if items.ty.is_error() {
                return items;
            }
            let Some(StmtKind::Let(local, _)) = before.first().map(|s| &s.kind) else { unreachable!("there is a list") };
            let each = Each { local: *local, before: before.clone(), items: items.clone() };
            c.cx().eaches.push(each);
            let result = match is_list {
                true => c.with_items(items, |c, items| c.expr(&call(field(items, "toList"), Vec::new()), None)),
                false => items,
            };
            super::call::after(std::mem::take(&mut before), result)
        })
    }

    /// Turns a call that ends a chain of streams into a loop, if possible.
    pub(crate) fn fuse(&mut self, call: Expr) -> Expr {
        if let Some(loop_) = self.fused(&call) {
            return loop_;
        }
        self.fused_items(&call).unwrap_or(call)
    }

    // ----- chains without streams -----

    /// Like `with_hidden`, for the array or the collection before the dot in `items.sum()`.
    pub(crate) fn with_items(&mut self, items: Expr, f: impl FnOnce(&mut Self, ast::Expr) -> Expr) -> Expr {
        let span = items.span;
        let name = Sym::new(ast::HIDDEN);
        let local = self.new_local(name, items.ty, true, span);
        let from = self.origin(&items).cloned().unwrap_or_else(|| items.clone());
        self.cx().chains.push(Chain { local, from, is_loop: false, is_replaced: false });
        let result = self.scoped(|c| {
            c.cx().scopes.last_mut().unwrap().push((name, local));
            f(c, super::call::node(ast::ExprKind::Name(name), span))
        });
        if self.cx().chains.iter().any(|c| c.local == local && c.is_replaced) {
            return result;
        }
        super::call::after(vec![Stmt { kind: StmtKind::Let(local, Some(items)), span }], result)
    }

    /// What a loop or a variable stands for that was made from a chain.
    fn origin(&mut self, e: &Expr) -> Option<&Expr> {
        let (local, is_loop) = match &e.kind {
            ExprKind::Local(id) => (*id, false),
            ExprKind::Block(code, _) => match code.first()?.kind {
                StmtKind::Let(id, _) => (id, true),
                _ => return None,
            },
            _ => return None,
        };
        self.cx().chains.iter().find(|c| c.local == local && c.is_loop == is_loop).map(|c| &c.from)
    }

    /// The type of what is in an array or a collection.
    pub(crate) fn item_of(&mut self, ty: Ty) -> Option<Ty> {
        let of = match self.types.elem(ty) {
            Some(elem) => elem,
            None => {
                let class = self.class_for(ty)?;
                let iterable = self.super_instance(class, self.special.iterable?)?;
                *self.class(iterable).args.first()?
            }
        };
        (!self.types.is_open(of) && !self.types.is_any(of)).then_some(of)
    }

    /// The two ends of `range(10)` or `range(1, 11)`.
    pub(crate) fn range_of(&self, e: &Expr) -> Option<(Expr, Expr)> {
        match self.stream_call(e)? {
            ("Globals", "range", [to]) => Some((Expr::constant(Const::Int(0), Ty::INT, e.span), to.clone())),
            ("Globals", "range", [from, to]) => Some((from.clone(), to.clone())),
            _ => None,
        }
    }

    /// `$around(grid, cell)` for `around(grid, cell)`: the same cells, one after the other and without an array.
    pub(crate) fn neighbors_of(&mut self, e: &Expr) -> Option<Expr> {
        let ("Globals", "around", args) = self.stream_call(e)? else { return None };
        let args = args.to_vec();
        let ExprKind::Call(Callee::Func(f), _) = e.kind else { return None };
        let found = self.global_functions(Sym::new("around"));
        let known = |m: &TemplateId| self.template(*m).insts.iter().find(|(_, own)| **own == f).map(|(types, _)| types.clone());
        let (i, types) = found.iter().enumerate().find_map(|(i, m)| Some((i, known(m)?)))?;
        let steps = *self.global_functions(Sym::new("$around")).get(i)?;
        let ret = self.signature(steps).ret;
        let f = self.instance(steps, types);
        Some(Expr::new(ExprKind::Call(Callee::Func(f), args), ret, e.span))
    }

    fn fused_items(&mut self, call: &Expr) -> Option<Expr> {
        self.cx().before_chain.clear();
        let (class, name, args) = self.stream_call(call)?;
        if !matches!(class, "Globals" | "Collection" | "Iterable" | "Array") || self.files[self.env.file].is_java {
            return None;
        }
        let items = args.first()?;
        let mut of = self.item_of(items.ty)?;
        let mut steps = Vec::new();
        let is_array = self.types.elem(call.ty).is_some();
        let whole = || Some(End::Collect("gather", if is_array { "toArray" } else { "toOwnList" }));
        let mut numbers = |c: &mut Self, f: &[Expr]| {
            if let [f] = f {
                let f = c.known_function(f)?;
                of = c.funcs[f.func.0 as usize].ret;
                steps.push(Step::Map(f, of));
            }
            // Numbers that may be missing, as in `a.map(x -> ages[x]).max()`.
            if let Some(number) = c.types.unboxed(of).filter(|t| matches!(*t, Ty::INT | Ty::LONG | Ty::DOUBLE)) {
                of = number;
                steps.push(Step::Convert(of));
            }
            Some(match of {
                Ty::INT => "Int",
                Ty::LONG => "Long",
                Ty::DOUBLE => "Double",
                _ => return None,
            })
        };
        let mut start = items;
        let end = match (name, &args[1..]) {
            ("sum" | "intSum" | "longSum" | "bigSum", f @ ([] | [_])) => {
                let how = match numbers(self, f)? {
                    "Int" => "sumOfInts",
                    "Long" => "sumOfLongs",
                    _ => "sumOfDoubles",
                };
                Some(End::Collect(how, match name {
                    "intSum" => "small",
                    "bigSum" => "exact",
                    _ => "total",
                }))
            }
            ("mean", f @ ([] | [_])) => {
                numbers(self, f)?;
                Some(End::Collect("meanOf", "result"))
            }
            ("max" | "min", []) => {
                let how = match numbers(self, &[])? {
                    "Int" => "limitsOfInts",
                    "Long" => "limitsOfLongs",
                    _ => "limitsOfDoubles",
                };
                Some(End::Collect(how, if name == "max" { "most" } else { "least" }))
            }
            ("count", [test]) => {
                steps.push(Step::Filter(self.known_function(test)?));
                Some(End::Count(false))
            }
            ("any", [f]) => Some(End::Search(self.known_function(f)?, true, true)),
            ("all", [f]) => Some(End::Search(self.known_function(f)?, false, false)),
            ("find", [f]) => {
                steps.push(Step::Filter(self.known_function(f)?));
                Some(End::FirstOrNull)
            }
            ("forEach", [f]) if !self.has_own("forEach") => Some(End::Each(self.known_function(f)?)),
            ("reduce", [first, f]) => {
                of = call.ty;
                Some(End::Reduce(first.clone(), self.known_function(f)?))
            }
            ("toSet", []) => {
                of = self.item_of(call.ty)?;
                Some(End::Collect("seen", ""))
            }
            ("toList", []) => Some(End::Collect("gather", "toGrowing")),
            ("toArray" | "toIntArray" | "toLongArray" | "toDoubleArray", []) => {
                let of = self.types.elem(call.ty)?;
                steps.push(Step::Convert(of));
                Some(End::Collect("gather", "toArray"))
            }
            ("map" | "filter" | "take" | "skip" | "takeWhile" | "distinct", _) => {
                start = call;
                whole()
            }
            _ => None,
        }?;
        if matches!(end, End::Collect("gather", _)) {
            of = self.item_of(call.ty)?;
        }
        let own = steps.len();
        let from = self.unfold_items(start, &mut steps)?;
        steps.reverse();
        // A single step is as fast in the library.
        let least = match name {
            _ if std::ptr::eq(start, call) => 2,
            "sum" | "intSum" | "longSum" | "bigSum" | "mean" => 1,
            _ => own + 1,
        };
        if steps.len() < least && matches!(from, Start::Array(_) | Start::Collection(_)) {
            return None;
        }
        let result = self.loop_over(from, steps, end, of, call)?;
        // The variables that this makes superfluous.
        let mut at = items;
        while let ExprKind::Upcast(inner) = &at.kind {
            at = inner;
        }
        if let ExprKind::Local(id) = at.kind {
            for c in &mut self.cx().chains {
                c.is_replaced |= c.local == id;
            }
        }
        if let ExprKind::Block(code, _) = &result.kind {
            if let Some(StmtKind::Let(local, _)) = code.first().map(|s| &s.kind) {
                let (local, from) = (*local, self.resolved(call));
                self.cx().chains.push(Chain { local, from, is_loop: true, is_replaced: false });
            }
        }
        Some(result)
    }

    /// The call with what its items came from in place of the variable for them.
    fn resolved(&mut self, call: &Expr) -> Expr {
        let mut call = call.clone();
        if let ExprKind::Call(_, args) = &mut call.kind {
            let mut at = &mut args[0];
            while matches!(at.kind, ExprKind::Upcast(_)) {
                let ExprKind::Upcast(inner) = &mut at.kind else { unreachable!("it was just seen") };
                at = inner;
            }
            if let Some(from) = self.origin(at) {
                *at = from.clone();
            }
        }
        call
    }

    /// Takes a chain on arrays and collections apart, from its end to its start.
    fn unfold_items(&mut self, e: &Expr, steps: &mut Vec<Step>) -> Option<Start> {
        let mut e = e;
        while let ExprKind::Upcast(inner) = &e.kind {
            e = inner;
        }
        if let Some(from) = self.origin(e) {
            let from = from.clone();
            return self.unfold_items(&from, steps);
        }
        // `each a * each b`
        if let ExprKind::Block(code, _) = &e.kind {
            if let Some(StmtKind::Let(id, _)) = code.first().map(|s| &s.kind) {
                if let Some(each) = self.cx().eaches.iter().find(|e| e.local == *id) {
                    let (before, items) = (each.before.clone(), each.items.clone());
                    let start = self.unfold_items(&items, steps)?;
                    self.cx().before_chain.extend(before);
                    return Some(start);
                }
            }
        }
        // `a.take(3)`, whose `a` stands in a variable.
        if let ExprKind::Block(code, inner) = &e.kind {
            if let ([Stmt { kind: StmtKind::Let(id, _), .. }], ExprKind::Call(..)) = (&code[..], &inner.kind) {
                if self.cx().chains.iter().any(|c| c.local == *id && !c.is_loop) {
                    let count = steps.len();
                    let start = self.unfold_items(inner, steps)?;
                    if steps.len() > count {
                        return Some(start);
                    }
                }
            }
        }
        if let Some((from, to)) = self.range_of(e) {
            return Some(Start::Range(from, to, false));
        }
        let of = self.item_of(e.ty)?;
        let step = match self.stream_call(e) {
            Some(("Collection" | "Array", "map", [_, f])) if !self.has_own("map") => {
                self.known_function(f).map(|f| Step::Map(f, of))
            }
            Some(("Collection" | "Array", "filter", [_, f])) if !self.has_own("filter") => {
                self.known_function(f).map(Step::Filter)
            }
            Some(("Globals", "take", [_, n])) => Some(Step::Limit(self.cast_number(n.clone(), Ty::LONG))),
            Some(("Globals", "skip", [_, n])) => Some(Step::Skip(self.cast_number(n.clone(), Ty::LONG))),
            Some(("Globals", "takeWhile", [_, f])) => self.known_function(f).map(Step::TakeWhile),
            Some(("Globals", "distinct", [_])) => Some(Step::Distinct(None)),
            _ => None,
        };
        if let (Some(step), ExprKind::Call(_, args)) = (step, &e.kind) {
            self.item_of(args[0].ty)?;
            steps.push(step);
            return self.unfold_items(&args[0], steps);
        }
        if let Some(cells) = self.neighbors_of(e) {
            return Some(Start::Around(cells));
        }
        Some(match self.types.elem(e.ty).is_some() {
            true => Start::Array(e.clone()),
            false => Start::Collection(e.clone()),
        })
    }

    // ----- streams -----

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
            ("count", []) => Some(End::Count(true)),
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
        if matches!(end, End::Count(_)) && steps.iter().all(is_known) {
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
        let classes = ["Globals", "Collection", "Iterable", "Array", "IntStream", "LongStream", "DoubleStream", "Stream", "Arrays", "Collectors", "String", "CharSequence"];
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
            ("Collection", "stream", [items]) if !self.has_own("stream") => {
                return Some(Start::Collection(items.clone()));
            }
            ("Arrays", "stream", [array]) => return Some(Start::Array(array.clone())),
            ("String" | "CharSequence", "chars" | "codePoints", [text]) => {
                return Some(Start::Array(self.call_plain(text.clone(), "$chars")));
            }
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
            ("Collection", "stream") => !self.has_own("stream"),
            ("Arrays", "stream") | ("String" | "CharSequence", "chars" | "codePoints") => true,
            (_, "of" | "range" | "rangeClosed" | "iterate" | "generate" | "empty" | "ofNullable") => true,
            (_, "parallel" | "concat" | "onClose") => false,
            _ => args.first().is_some_and(|a| self.is_one_thread(a)),
        }
    }

    /// Whether the program has a method of that name, which may take the place of the usual one.
    fn has_own(&self, name: &str) -> bool {
        // The accessor of a record is not in the tokens.
        let name = Sym::new(name);
        self.own_steps.contains(&name) || self.templates.iter().any(|t| t.owner.is_some() && t.env.file != STD && t.ast.name == name)
    }

    /// Gets ready to go through a collection: what tells whether there is another value, and what
    /// gives it. The most common kind of list is read without an iterator.
    pub(crate) fn walk(&mut self, items: Expr, code: &mut Vec<Stmt>) -> (Expr, Expr) {
        if let Some(steps) = self.neighbors_of(&items) {
            let steps = self.store_changing("steps", steps, code);
            return (self.call_plain(steps.clone(), "hasNext"), self.call_plain(steps, "next"));
        }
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
        let first = std::mem::take(&mut self.cx().before_chain);
        if !first.is_empty() {
            // The chain has a variable of its own at the start, by which `origin` knows it.
            self.store("chain", Expr::constant(Const::Int(0), Ty::INT, span), &mut code);
            code.extend(first);
        }
        let is_whole = !steps.iter().any(Step::leaves_out);
        let no_size = Expr::constant(Const::Int(0), Ty::INT, span);
        let mut size = no_size.clone();

        let mut is_from_zero = false;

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
                is_from_zero = matches!(from.kind, ExprKind::Const(Const::Int(0)));
                let from = self.store("from", from, &mut code);
                let to = self.cast_number(to, ty);
                let to = self.store("to", to, &mut code);
                if ty == Ty::INT && !is_closed {
                    let is_some = self.make_binary(BinOp::Gt, to.clone(), from.clone(), Ty::BOOL, span);
                    let count = match is_from_zero {
                        true => to.clone(),
                        false => self.make_binary(BinOp::Sub, to.clone(), from.clone(), Ty::INT, span),
                    };
                    let kind = ExprKind::Cond(Box::new(is_some), Box::new(count), Box::new(no_size.clone()));
                    size = Expr::new(kind, Ty::INT, span);
                }
                Start::Range(from, to, is_closed)
            }
            Start::Collection(items) => Start::Collection(self.store("items", items, &mut code)),
            Start::Around(cells) => {
                let cells = self.store_changing("cells", cells, &mut code);
                let count = self.call_plain(cells.clone(), "count");
                size = self.store("count", count, &mut code);
                Start::Around(cells)
            }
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
            Start::Around(cells) => self.call_plain(cells.clone(), "next").ty,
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
        // Where the next value goes, if it is known how many there will be.
        let is_counted = matches!(&start, Start::Range(from, _, false) if from.ty == Ty::INT || self.types.elem(from.ty).is_some());
        let (mut last, result) = match end {
            End::Collect("gather", how @ ("toArray" | "toOwnList" | "toGrowing")) if is_whole && is_counted => {
                let ty = self.types.array(of);
                let made = Expr::new(ExprKind::NewArray(vec![size]), ty, span);
                let all = self.store("all", made, &mut state);
                let result = match how {
                    "toArray" => all.clone(),
                    _ => self.stream_helper("asList", vec![of], vec![all.clone()], span)?,
                };
                (Last::Put(all.clone(), all), self.upcast(result, call.ty))
            }
            End::Collect(how, result) => {
                let args = match how {
                    "gather" => vec![if is_whole || matches!(start, Start::Around(_)) { size } else { no_size }],
                    _ => Vec::new(),
                };
                let of = if matches!(how, "gather" | "seen") { vec![of] } else { Vec::new() };
                let made = self.stream_helper(how, of, args, span)?;
                let all = self.store_changing("all", made, &mut state);
                let result = if result.is_empty() { all.clone() } else { self.call_plain(all.clone(), result) };
                // The largest one of an `int?[]` is an `int?`, too.
                let result = match result.ty.is_prim() {
                    true => self.coerce(result, call.ty),
                    false => self.upcast(result, call.ty),
                };
                (Last::Add(all), result)
            }
            End::Count(is_long) => {
                let n = self.store_changing("n", Expr::constant(Const::Int(0), Ty::LONG, span), &mut state);
                (Last::Count(n.clone()), if is_long { n } else { self.cast_number(n, Ty::INT) })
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
            End::ReduceAll(_) | End::First | End::FirstOrNull => {
                let zero = match of {
                    Ty::BOOL => Const::Bool(false),
                    ty if ty.is_floating() => Const::Float(0.0),
                    ty if ty.is_prim() => Const::Int(0),
                    ty if self.types.class_of(ty).is_some() => Const::Null,
                    ty if self.types.elem(ty).is_some() || self.types.is_nullable(ty) => Const::Null,
                    _ => return None,
                };
                let or_null = matches!(end, End::FirstOrNull);
                let f = match end {
                    End::ReduceAll(f) => Some(self.ready(f, &mut code)),
                    _ => None,
                };
                let found = self.store_changing("found", yes(false), &mut state);
                let result = self.store_changing("result", Expr::constant(zero, of, span), &mut state);
                let (how, args) = match of {
                    _ if or_null => ("orNull", vec![of]),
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
                if let Last::Put(_, at) = &mut last {
                    *at = match is_array || is_from_zero {
                        true => i.clone(),
                        false => self.make_binary(BinOp::Sub, i.clone(), from.clone(), Ty::INT, span),
                    };
                }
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
            Start::Around(cells) => {
                let cond = self.call_plain(cells.clone(), "hasNext");
                (cond, Vec::new(), self.call_plain(cells, "next"))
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
                Last::Put(all, at) => {
                    let of = self.types.elem(all.ty).expect("it is an array");
                    let x = self.coerce(x, of);
                    let place = ExprKind::Index(Box::new(all.clone()), Box::new(at.clone()));
                    out.push(run(set(&Expr::new(place, of, span), x)));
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

    pub(crate) fn store(&mut self, name: &str, value: Expr, out: &mut Vec<Stmt>) -> Expr {
        let (ty, span) = (value.ty, value.span);
        let id = self.new_local(Sym::new(name), ty, true, span);
        out.push(Stmt { kind: StmtKind::Let(id, Some(value)), span });
        Expr::new(ExprKind::Local(id), ty, span)
    }

    pub(crate) fn store_changing(&mut self, name: &str, value: Expr, out: &mut Vec<Stmt>) -> Expr {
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
    pub(crate) fn stream_helper(&mut self, name: &str, type_args: Vec<Ty>, args: Vec<Expr>, span: Span) -> Option<Expr> {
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
    /// Puts the value into an array, at this position.
    Put(Expr, Expr),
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

pub(crate) fn add_to(place: &Expr, value: Expr) -> Expr {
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

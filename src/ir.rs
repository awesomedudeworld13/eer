//! The checked program: names are resolved, types are known, conversions are spelled out, and
//! generic code has been copied for each set of types it is used with.

use crate::ast::BinOp;
use crate::source::{Span, Sym};
use crate::types::{ClassId, Ty, TyKind, Types};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FuncId(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GlobalId(pub u32);

/// A local variable of the function it appears in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LocalId(pub u32);

/// Something that `break` or `continue` can leave.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TargetId(pub u32);

/// A variable that lambdas or local classes use as well as the function that declares it.
/// All of them refer to it by the same `CellId`, whatever its `LocalId` is there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CellId(pub u32);

#[derive(Debug, Default)]
pub struct Cell {
    /// The variable changes, so it lives on the heap where everyone sees the new value.
    /// Otherwise each function has a copy of its own.
    pub mutated: bool,
}

#[derive(Debug, Clone)]
pub struct Local {
    pub name: Sym,
    pub ty: Ty,
    pub cell: Option<CellId>,
    /// The variable is assigned after its declaration.
    pub mutated: bool,
    /// Assigned inside a `try`, so its value must survive an exception.
    pub in_try: bool,
    /// Declared inside an expression, as in `x instanceof Point p`.
    pub hoisted: bool,
}

/// A variable of an enclosing function, seen from inside a lambda or local class.
#[derive(Debug, Clone, Copy)]
pub struct Capture {
    pub local: LocalId,
    /// Its position among the variables that the object of the lambda or class holds. That
    /// object is always the first parameter.
    pub slot: usize,
}

#[derive(Debug, Default)]
pub struct Body {
    pub locals: Vec<Local>,
    pub params: Vec<LocalId>,
    pub captures: Vec<Capture>,
    pub code: Vec<Stmt>,
}

impl Body {
    pub fn local(&self, id: LocalId) -> &Local {
        &self.locals[id.0 as usize]
    }
}

#[derive(Debug, Clone)]
pub struct Stmt {
    pub kind: StmtKind,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum StmtKind {
    Expr(Expr),
    Let(LocalId, Option<Expr>),
    If(Expr, Vec<Stmt>, Vec<Stmt>),
    Loop {
        target: TargetId,
        cond: Option<Expr>,
        /// False for `do ... while`.
        test_first: bool,
        step: Vec<Expr>,
        body: Vec<Stmt>,
        /// Variables of a `for` loop. Each round gets its own copy if a lambda captures them.
        fresh: Vec<LocalId>,
    },
    Switch(Box<Switch>),
    Throw(Expr),
    Try(Box<Try>),
    /// Statements that `break` can leave, if there is a target.
    Block(Option<TargetId>, Vec<Stmt>),
    Break(TargetId),
    Continue(TargetId),
    Return(Option<Expr>),
    /// Prints a message with the source position and stops, unless the condition holds.
    Assert { cond: Expr, text: Rc<str>, message: Option<Expr> },
    Asm(Box<Asm>),
}

/// Assembly code. It can only change local variables; other statements copy those to where the
/// results belong.
#[derive(Debug, Clone)]
pub struct Asm {
    pub template: String,
    pub outputs: Vec<(Rc<str>, LocalId)>,
    pub inputs: Vec<(Rc<str>, Expr)>,
    pub clobbers: Vec<Rc<str>>,
}

/// Runs `body`. If that throws something, `exception` holds it and `handler` runs. `finally`
/// runs at the end in any case. Without a handler, `exception` tells it whether there was one.
#[derive(Debug, Clone)]
pub struct Try {
    pub id: TargetId,
    pub exception: LocalId,
    pub body: Vec<Stmt>,
    pub handler: Option<Vec<Stmt>>,
    pub finally: Option<Vec<Stmt>>,
}

/// Goes to one of several groups of statements. Each runs on into the next one, unless
/// something leaves it.
#[derive(Debug, Clone)]
pub struct Switch {
    pub target: TargetId,
    /// What constants are compared with. Reading it again gives the same value.
    pub subject: Expr,
    /// A reference that must not be `null`.
    pub required: Option<Expr>,
    /// The first test that holds decides which group to run.
    pub tests: Vec<(Test, usize)>,
    /// The group for everything else.
    pub default: Option<usize>,
    /// One of the tests always holds, or there is a default.
    pub is_complete: bool,
    pub groups: Vec<Vec<Stmt>>,
}

#[derive(Debug, Clone)]
pub enum Test {
    Is(Const),
    If(Expr),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Const {
    /// Integers, characters and booleans, in the range of their type.
    Int(i128),
    Float(f64),
    Bool(bool),
    Str(Rc<str>),
    Null,
}

#[derive(Debug, Clone)]
pub struct Expr {
    pub kind: ExprKind,
    pub ty: Ty,
    pub span: Span,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnOp {
    Neg,
    Not,
    BitNot,
}

#[derive(Debug, Clone)]
pub enum ExprKind {
    Const(Const),
    Local(LocalId),
    Global(GlobalId),
    Unary(UnOp, Box<Expr>),
    /// Both operands have the same type, except for shifts.
    Binary(BinOp, Box<Expr>, Box<Expr>),
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
    Cond(Box<Expr>, Box<Expr>, Box<Expr>),
    /// Converts between number types.
    Cast(Box<Expr>),
    /// Treats a reference as another reference type that it is known to have.
    Upcast(Box<Expr>),
    /// Checks that a reference has the type, and fails if it does not. `null` always passes.
    Downcast(Box<Expr>),
    /// Whether an object belongs to a class. If that is a generic class without type
    /// arguments, any arguments will do.
    InstanceOf(Box<Expr>, ClassId),
    /// Stores a value in a local variable, and is always true.
    Bind(LocalId, Box<Expr>),
    /// From a primitive value to its nullable type, and back, which fails on `null`.
    Wrap(Box<Expr>),
    Unwrap(Box<Expr>),
    /// From a primitive value, a struct or their nullable type to an object.
    Box(Box<Expr>),
    /// From an object back to the nullable type. For a struct also to the plain one, if the
    /// object is known to exist.
    Unbox(Box<Expr>),
    /// The same, but the object only lives until the end of the statement.
    StackBox(Box<Expr>),
    /// The text of an object: the result of the given `toString`, or `null`.
    Text(Box<Expr>, Callee),
    /// A field of an object, with the class that declares it and its position there.
    Field(Box<Expr>, ClassId, u32),
    /// What a pointer points at.
    Deref(Box<Expr>),
    /// The address of a place, or of a copy of any other value.
    AddrOf(Box<Expr>),
    /// The value of a place at this point. Later changes of the place do not matter.
    Copy(Box<Expr>),
    Index(Box<Expr>, Box<Expr>),
    ArrayLength(Box<Expr>),
    /// An ordinary array with the elements of one that is stored in place.
    ToArray(Box<Expr>),
    New(Box<New>),
    /// An array of zeros. More than one length makes arrays of arrays.
    NewArray(Vec<Expr>),
    ArrayLit(Vec<Expr>),
    /// The value is the one that was stored.
    Assign(Box<Expr>, Box<Expr>),
    /// `place op= value`: computes in the type of `value` and converts back.
    /// `old` makes the result the value from before, as for `i++`.
    OpAssign { op: BinOp, place: Box<Expr>, value: Box<Expr>, compute: Ty, old: bool },
    Call(Callee, Vec<Expr>),
    /// Joins the text of all parts.
    Concat(Vec<Expr>),
    /// parts, separator, end
    Print(Vec<Expr>, Option<Box<Expr>>, Option<Box<Expr>>),
    /// Runs statements and then produces a value.
    Block(Vec<Stmt>, Box<Expr>),
    /// The number of bytes that a value of the type takes up.
    Size(Ty),
    /// Whether a method may change the struct it is called on. That is only known at the end.
    ChangesThis(FuncId),
}

#[derive(Debug, Clone)]
pub struct New {
    pub class: ClassId,
    pub constructor: Option<FuncId>,
    pub args: Vec<Expr>,
    /// Fields that are set before the constructor runs.
    pub presets: Vec<(ClassId, u32, Expr)>,
    /// Variables of enclosing functions that the class and its parents use, by position.
    pub captures: Vec<(ClassId, u32, LocalId)>,
    /// Sets the fields of an anonymous class after the constructor of its parent.
    pub after: Option<FuncId>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Callee {
    Func(FuncId),
    /// Calls the version of the method that belongs to the class of the first argument.
    Virtual(FuncId),
}

/// Where a function comes from decides how it is named and declared in C.
#[derive(Debug, Clone, PartialEq)]
pub enum Linkage {
    /// Compiled from Eer.
    Eer,
    /// Compiled from Eer, and called by the runtime under this name.
    Exported(String),
    /// Part of the runtime, which already declares it.
    Runtime(String),
    /// A C function that the program declared with `native`.
    C(String),
}

#[derive(Debug)]
pub struct Func {
    /// The name shown in stack traces, such as `Dog.speak`.
    pub name: String,
    pub linkage: Linkage,
    pub params: Vec<Ty>,
    /// The first parameter is an object, which must not be `null`.
    pub has_this: bool,
    /// A method of a struct that may change the struct it is called on.
    pub changes_this: bool,
    pub c_variadic: bool,
    pub ret: Ty,
    pub body: Option<Body>,
    pub span: Span,
    /// From the standard library, so left out of stack traces.
    pub is_std: bool,
    pub inline: bool,
    /// The class it belongs to, whose code can rely on its static fields.
    pub class: Option<u32>,
    /// Sets those fields. Calling this function makes sure that it has run.
    pub class_init: Option<InitId>,
    /// Does something that shows, such as writing a file. Only for native functions; what the
    /// others do is clear from their code.
    pub has_effects: bool,
}

/// Code that sets static fields or a global variable, once.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct InitId(pub u32);

#[derive(Debug)]
pub struct Init {
    /// The class, unless this sets a variable outside of one.
    pub class: Option<u32>,
    pub name: String,
    pub func: FuncId,
    /// The class that this one extends goes first.
    pub parent: Option<InitId>,
}

#[derive(Debug)]
pub struct Global {
    pub name: String,
    pub ty: Ty,
    /// The value, if it is known without running the program.
    pub value: Option<Const>,
    /// The code that sets it otherwise.
    pub init: Option<InitId>,
    pub is_volatile: bool,
    pub span: Span,
}

impl Expr {
    pub fn new(kind: ExprKind, ty: Ty, span: Span) -> Expr {
        Expr { kind, ty, span }
    }

    pub fn constant(c: Const, ty: Ty, span: Span) -> Expr {
        Expr { kind: ExprKind::Const(c), ty, span }
    }

    /// Takes the place of an expression that had an error.
    pub fn error(span: Span) -> Expr {
        Expr::constant(Const::Null, Ty::ERROR, span)
    }

    /// What this is stored in, if it is only a part of that: `line.from` for `line.from.x`, if
    /// that is a struct and no object.
    pub fn whole(&self, types: &Types) -> Option<&Expr> {
        let (ExprKind::Field(of, ..) | ExprKind::Index(of, _) | ExprKind::Unwrap(of)) = &self.kind else {
            return None;
        };
        let is_in_place = matches!(types.kind(of.ty), TyKind::Struct(_) | TyKind::Fixed(..) | TyKind::Boxed(_));
        is_in_place.then_some(of)
    }

    /// The same as `root`, to put something else there.
    pub fn root_mut(&mut self, types: &Types) -> &mut Expr {
        if self.whole(types).is_none() {
            return self;
        }
        match &mut self.kind {
            ExprKind::Field(of, ..) | ExprKind::Index(of, _) | ExprKind::Unwrap(of) => of.root_mut(types),
            _ => unreachable!("it is a part of something"),
        }
    }

    /// The variable, element or memory that this is a part of. A change of the part changes
    /// that as well: `line` for `line.from.x`.
    pub fn root(&self, types: &Types) -> &Expr {
        self.whole(types).map_or(self, |of| of.root(types))
    }

    /// Whether this stands for something in memory, and not only for a copy of it.
    pub fn is_place(&self, types: &Types) -> bool {
        matches!(
            self.root(types).kind,
            ExprKind::Local(_) | ExprKind::Global(_) | ExprKind::Deref(_) | ExprKind::Field(..) | ExprKind::Index(..)
        )
    }

    pub fn as_const(&self) -> Option<&Const> {
        match &self.kind {
            ExprKind::Const(c) => Some(c),
            _ => None,
        }
    }
}

/// A piece of code.
#[derive(Clone, Copy)]
pub enum Node<'a> {
    Stmt(&'a Stmt),
    Expr(&'a Expr),
}

/// Calls `f` for every statement and expression, from the outside to the inside.
pub fn walk<'a>(stmts: &'a [Stmt], f: &mut dyn FnMut(Node<'a>)) {
    for s in stmts {
        f(Node::Stmt(s));
        match &s.kind {
            StmtKind::Expr(e) | StmtKind::Throw(e) => walk_expr(e, f),
            StmtKind::Let(_, e) | StmtKind::Return(e) => e.iter().for_each(|e| walk_expr(e, f)),
            StmtKind::If(c, a, b) => {
                walk_expr(c, f);
                walk(a, f);
                walk(b, f);
            }
            StmtKind::Loop { cond, step, body, .. } => {
                cond.iter().chain(step).for_each(|e| walk_expr(e, f));
                walk(body, f);
            }
            StmtKind::Switch(s) => {
                s.required.iter().chain([&s.subject]).for_each(|e| walk_expr(e, f));
                for (test, _) in &s.tests {
                    if let Test::If(e) = test {
                        walk_expr(e, f);
                    }
                }
                s.groups.iter().for_each(|g| walk(g, f));
            }
            StmtKind::Try(t) => {
                walk(&t.body, f);
                t.handler.iter().chain(&t.finally).for_each(|code| walk(code, f));
            }
            StmtKind::Block(_, body) => walk(body, f),
            StmtKind::Break(_) | StmtKind::Continue(_) => {}
            StmtKind::Assert { cond, message, .. } => {
                message.iter().chain([cond]).for_each(|e| walk_expr(e, f));
            }
            StmtKind::Asm(asm) => asm.inputs.iter().for_each(|(_, e)| walk_expr(e, f)),
        }
    }
}

fn walk_expr<'a>(e: &'a Expr, f: &mut dyn FnMut(Node<'a>)) {
    f(Node::Expr(e));
    match &e.kind {
        ExprKind::Const(_) | ExprKind::Local(_) | ExprKind::Global(_) | ExprKind::Size(_) | ExprKind::ChangesThis(_) => {}
        ExprKind::Unary(_, a)
        | ExprKind::Cast(a)
        | ExprKind::Upcast(a)
        | ExprKind::Downcast(a)
        | ExprKind::InstanceOf(a, _)
        | ExprKind::Bind(_, a)
        | ExprKind::Wrap(a)
        | ExprKind::Unwrap(a)
        | ExprKind::Box(a)
        | ExprKind::Unbox(a)
        | ExprKind::StackBox(a)
        | ExprKind::Text(a, _)
        | ExprKind::Field(a, ..)
        | ExprKind::Deref(a)
        | ExprKind::AddrOf(a)
        | ExprKind::Copy(a)
        | ExprKind::ArrayLength(a)
        | ExprKind::ToArray(a) => walk_expr(a, f),
        ExprKind::New(new) => {
            let presets = new.presets.iter().map(|(_, _, e)| e);
            new.args.iter().chain(presets).for_each(|e| walk_expr(e, f));
        }
        ExprKind::Binary(_, a, b)
        | ExprKind::Index(a, b)
        | ExprKind::And(a, b)
        | ExprKind::Or(a, b)
        | ExprKind::Assign(a, b)
        | ExprKind::OpAssign { place: a, value: b, .. } => {
            walk_expr(a, f);
            walk_expr(b, f);
        }
        ExprKind::Cond(a, b, c) => {
            walk_expr(a, f);
            walk_expr(b, f);
            walk_expr(c, f);
        }
        ExprKind::Call(_, args)
        | ExprKind::Concat(args)
        | ExprKind::NewArray(args)
        | ExprKind::ArrayLit(args) => args.iter().for_each(|a| walk_expr(a, f)),
        ExprKind::Print(parts, sep, end) => {
            parts.iter().for_each(|a| walk_expr(a, f));
            sep.iter().chain(end).for_each(|a| walk_expr(a, f));
        }
        ExprKind::Block(stmts, value) => {
            walk(stmts, f);
            walk_expr(value, f);
        }
    }
}

/// Calls `f` with the root of every place that some code changes, as a whole or in part, and
/// with whether that happens through its address. Taking the address of something counts as
/// changing it, and so does calling a method that may change the struct it is called on.
pub fn changed_places<'a>(
    code: &'a [Stmt],
    funcs: &[Func],
    types: &Types,
    f: &mut dyn FnMut(&'a Expr, bool),
) {
    // The object of a method that does not change it. It is what `walk` comes to next.
    let mut harmless: *const Expr = std::ptr::null();
    walk(code, &mut |node| {
        let Node::Expr(e) = node else { return };
        match &e.kind {
            ExprKind::Assign(place, _) | ExprKind::OpAssign { place, .. } => f(place.root(types), false),
            ExprKind::Call(Callee::Func(callee), args) => {
                let callee = &funcs[callee.0 as usize];
                if callee.has_this && !callee.changes_this {
                    harmless = args.as_ptr();
                }
            }
            ExprKind::AddrOf(place) if !std::ptr::eq(e, harmless) => f(place.root(types), true),
            _ => {}
        }
    });
}

/// Calls `f` for every statement, including those inside others. Expressions are left out, and
/// so are the statements that some of them contain.
pub fn change_stmts(stmts: &mut [Stmt], f: &mut dyn FnMut(&mut StmtKind)) {
    for s in stmts {
        f(&mut s.kind);
        match &mut s.kind {
            StmtKind::If(_, a, b) => {
                change_stmts(a, f);
                change_stmts(b, f);
            }
            StmtKind::Loop { body, .. } | StmtKind::Block(_, body) => change_stmts(body, f),
            StmtKind::Switch(s) => s.groups.iter_mut().for_each(|g| change_stmts(g, f)),
            StmtKind::Try(t) => {
                change_stmts(&mut t.body, f);
                t.handler.iter_mut().chain(&mut t.finally).for_each(|code| change_stmts(code, f));
            }
            StmtKind::Expr(_)
            | StmtKind::Throw(_)
            | StmtKind::Let(..)
            | StmtKind::Break(_)
            | StmtKind::Continue(_)
            | StmtKind::Return(_)
            | StmtKind::Asm(_)
            | StmtKind::Assert { .. } => {}
        }
    }
}

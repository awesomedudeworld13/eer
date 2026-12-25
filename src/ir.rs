//! The checked program: names are resolved, types are known, conversions are spelled out, and
//! generic code has been copied for each set of types it is used with.

use crate::ast::BinOp;
use crate::source::{Span, Sym};
use crate::types::{ClassId, Ty};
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
    /// Statements that `break` can leave, if there is a target.
    Block(Option<TargetId>, Vec<Stmt>),
    Break(TargetId),
    Continue(TargetId),
    Return(Option<Expr>),
    /// Prints a message with the source position and stops, unless the condition holds.
    Assert { cond: Expr, text: Rc<str>, message: Option<Expr> },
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
    /// From a primitive value or its nullable type to an object, and back.
    Box(Box<Expr>),
    Unbox(Box<Expr>),
    /// The same, but the object only lives until the end of the statement.
    StackBox(Box<Expr>),
    /// The text of an object: the result of the given `toString`, or `null`.
    Text(Box<Expr>, Callee),
    /// A field of an object, with the class that declares it and its position there.
    Field(Box<Expr>, ClassId, u32),
    Index(Box<Expr>, Box<Expr>),
    ArrayLength(Box<Expr>),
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

    pub fn as_const(&self) -> Option<&Const> {
        match &self.kind {
            ExprKind::Const(c) => Some(c),
            _ => None,
        }
    }
}

/// Calls `f` for every expression inside `e`, including `e` itself.
pub fn visit_expr(e: &Expr, f: &mut dyn FnMut(&Expr)) {
    f(e);
    match &e.kind {
        ExprKind::Const(_) | ExprKind::Local(_) | ExprKind::Global(_) => {}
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
        | ExprKind::ArrayLength(a) => visit_expr(a, f),
        ExprKind::New(new) => {
            let presets = new.presets.iter().map(|(_, _, e)| e);
            new.args.iter().chain(presets).for_each(|e| visit_expr(e, f));
        }
        ExprKind::Binary(_, a, b)
        | ExprKind::Index(a, b)
        | ExprKind::And(a, b)
        | ExprKind::Or(a, b)
        | ExprKind::Assign(a, b)
        | ExprKind::OpAssign { place: a, value: b, .. } => {
            visit_expr(a, f);
            visit_expr(b, f);
        }
        ExprKind::Cond(a, b, c) => {
            visit_expr(a, f);
            visit_expr(b, f);
            visit_expr(c, f);
        }
        ExprKind::Call(_, args)
        | ExprKind::Concat(args)
        | ExprKind::NewArray(args)
        | ExprKind::ArrayLit(args) => {
            args.iter().for_each(|a| visit_expr(a, f));
        }
        ExprKind::Print(parts, sep, end) => {
            parts.iter().for_each(|a| visit_expr(a, f));
            sep.iter().chain(end).for_each(|a| visit_expr(a, f));
        }
        ExprKind::Block(stmts, value) => {
            visit_stmts(stmts, f);
            visit_expr(value, f);
        }
    }
}

/// Calls `f` for every expression in the statements.
pub fn visit_stmts(stmts: &[Stmt], f: &mut dyn FnMut(&Expr)) {
    for s in stmts {
        match &s.kind {
            StmtKind::Expr(e) => visit_expr(e, f),
            StmtKind::Let(_, e) | StmtKind::Return(e) => e.iter().for_each(|e| visit_expr(e, f)),
            StmtKind::If(c, a, b) => {
                visit_expr(c, f);
                visit_stmts(a, f);
                visit_stmts(b, f);
            }
            StmtKind::Loop { cond, step, body, .. } => {
                cond.iter().chain(step).for_each(|e| visit_expr(e, f));
                visit_stmts(body, f);
            }
            StmtKind::Switch(s) => {
                visit_expr(&s.subject, f);
                s.required.iter().for_each(|e| visit_expr(e, f));
                for (test, _) in &s.tests {
                    if let Test::If(e) = test {
                        visit_expr(e, f);
                    }
                }
                s.groups.iter().for_each(|g| visit_stmts(g, f));
            }
            StmtKind::Block(_, body) => visit_stmts(body, f),
            StmtKind::Break(_) | StmtKind::Continue(_) => {}
            StmtKind::Assert { cond, message, .. } => {
                visit_expr(cond, f);
                message.iter().for_each(|e| visit_expr(e, f));
            }
        }
    }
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
            StmtKind::Expr(_)
            | StmtKind::Let(..)
            | StmtKind::Break(_)
            | StmtKind::Continue(_)
            | StmtKind::Return(_)
            | StmtKind::Assert { .. } => {}
        }
    }
}

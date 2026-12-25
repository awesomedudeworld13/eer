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

#[derive(Debug, Clone)]
pub struct Local {
    pub name: Sym,
    pub ty: Ty,
    /// A lambda uses this variable.
    pub captured: bool,
    /// The variable is assigned after its declaration.
    pub mutated: bool,
    /// Assigned inside a `try`, so its value must survive an exception.
    pub in_try: bool,
}

#[derive(Debug, Default)]
pub struct Body {
    pub locals: Vec<Local>,
    pub params: Vec<LocalId>,
    pub code: Vec<Stmt>,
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
    /// Statements that `break` can leave, if there is a target.
    Block(Option<TargetId>, Vec<Stmt>),
    Break(TargetId),
    Continue(TargetId),
    Return(Option<Expr>),
    /// Prints a message with the source position and stops, unless the condition holds.
    Assert { cond: Expr, text: Rc<str>, message: Option<Expr> },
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

#[derive(Debug, Clone, PartialEq)]
pub enum Callee {
    Func(FuncId),
}

/// Where a function comes from decides how it is named and declared in C.
#[derive(Debug, Clone, PartialEq)]
pub enum Linkage {
    /// Compiled from Eer.
    Eer,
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
    pub c_variadic: bool,
    pub ret: Ty,
    pub body: Option<Body>,
    pub span: Span,
    /// From the standard library, so left out of stack traces.
    pub is_std: bool,
    pub inline: bool,
}

#[derive(Debug)]
pub struct Global {
    pub name: String,
    pub ty: Ty,
    pub init: Option<Expr>,
    /// Variables used by `init`.
    pub init_locals: Vec<Local>,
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
        ExprKind::Unary(_, a) | ExprKind::Cast(a) | ExprKind::Upcast(a) => visit_expr(a, f),
        ExprKind::Binary(_, a, b)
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
        ExprKind::Call(_, args) | ExprKind::Concat(args) => {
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
            StmtKind::Block(_, body) => visit_stmts(body, f),
            StmtKind::Break(_) | StmtKind::Continue(_) => {}
            StmtKind::Assert { cond, message, .. } => {
                visit_expr(cond, f);
                message.iter().for_each(|e| visit_expr(e, f));
            }
        }
    }
}

/// The global variables and functions that code refers to.
#[derive(Default)]
pub struct Uses {
    pub globals: Vec<GlobalId>,
    pub funcs: Vec<FuncId>,
}

impl Uses {
    pub fn add(&mut self, e: &Expr) {
        match &e.kind {
            ExprKind::Global(g) => self.globals.push(*g),
            ExprKind::Call(Callee::Func(func), _) => self.funcs.push(*func),
            _ => {}
        }
    }

    pub fn of_expr(e: &Expr) -> Uses {
        let mut uses = Uses::default();
        visit_expr(e, &mut |e| uses.add(e));
        uses
    }

    pub fn of_stmts(stmts: &[Stmt]) -> Uses {
        let mut uses = Uses::default();
        visit_stmts(stmts, &mut |e| uses.add(e));
        uses
    }
}

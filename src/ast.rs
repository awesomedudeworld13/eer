//! The syntax tree, exactly as written in the source.

use crate::lexer::IntSuffix;
use crate::source::{Span, Sym};
use std::rc::Rc;

#[derive(Debug, Default)]
pub struct Module {
    pub imports: Vec<Import>,
    /// The names in `package a.b;`.
    pub package: Vec<Sym>,
    /// The files that this one imports, and those beside it whose classes it uses.
    pub near: Vec<u32>,
    pub funcs: Vec<Rc<FuncDecl>>,
    pub classes: Vec<Rc<ClassDecl>>,
    /// Variables declared outside any class.
    pub globals: Vec<Rc<FieldDecl>>,
    /// Which of `stream`, `map`, `filter` and `forEach` something in the file declares, even a class
    /// inside a function, and whether that is so for `iterator`. It may also only call one of its own.
    pub own_steps: Vec<Sym>,
    pub own_iterator: bool,
}

#[derive(Debug)]
pub struct Import {
    /// The last name can be `*`.
    pub path: Vec<Sym>,
    pub is_static: bool,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct Attr {
    pub name: Sym,
    pub args: Vec<Expr>,
    pub span: Span,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Visibility {
    #[default]
    Public,
    Protected,
    Private,
}

#[derive(Debug, Clone, Default)]
pub struct Modifiers {
    pub vis: Visibility,
    pub is_static: bool,
    pub is_final: bool,
    pub is_abstract: bool,
    pub is_native: bool,
    pub is_default: bool,
    pub is_unsafe: bool,
    pub is_volatile: bool,
    pub is_sealed: bool,
    pub is_synchronized: bool,
    pub is_transient: bool,
    pub attrs: Vec<Attr>,
}

impl Modifiers {
    /// The text in `@Name("text")`.
    pub fn text(&self, name: &str) -> Option<&str> {
        match &self.attr(name)?.args.first()?.kind {
            ExprKind::Str(s) => Some(s),
            _ => None,
        }
    }

    pub fn attr(&self, name: &str) -> Option<&Attr> {
        self.attrs.iter().find(|a| a.name.as_str() == name)
    }
}

#[derive(Debug, Clone)]
pub struct TypeParam {
    pub name: Sym,
    pub span: Span,
    /// `T extends A & B`
    pub bounds: Vec<TypeExpr>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FuncKind {
    Normal,
    Constructor,
    Operator,
}

#[derive(Debug)]
pub struct FuncDecl {
    pub kind: FuncKind,
    /// Operators are named `operator+`, `operator[]` and so on.
    pub name: Sym,
    pub name_span: Span,
    pub type_params: Vec<TypeParam>,
    pub params: Vec<Param>,
    /// `None` for constructors.
    pub ret: Option<TypeExpr>,
    /// What it says that it throws, which is not checked.
    pub throws: Vec<TypeExpr>,
    /// `None` for abstract, interface and native functions.
    pub body: Option<Block>,
    pub mods: Modifiers,
    /// The names in `int f(0, int x)`, which is a part of this function: that of the function and
    /// those of its parameters. Next to each is the one here.
    pub cases: Vec<(Span, Span)>,
}

#[derive(Debug, Clone)]
pub struct Param {
    pub name: Sym,
    pub span: Span,
    /// `None` for a lambda parameter without a type.
    pub ty: Option<TypeExpr>,
    pub default: Option<Expr>,
    /// `int... values`. For native functions this is C's `...` and the name is empty.
    pub variadic: bool,
    pub is_final: bool,
    /// `int& count`: the function works on the variable of its caller.
    pub by_ref: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClassKind {
    Class,
    Struct,
    Interface,
    Enum,
    Record,
}

impl ClassKind {
    pub fn text(self) -> &'static str {
        match self {
            ClassKind::Class => "class",
            ClassKind::Struct => "struct",
            ClassKind::Interface => "interface",
            ClassKind::Enum => "enum",
            ClassKind::Record => "record",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ClassDecl {
    pub kind: ClassKind,
    pub name: Sym,
    pub name_span: Span,
    pub type_params: Vec<TypeParam>,
    pub parent: Option<TypeExpr>,
    /// Interfaces a class implements, or that an interface extends.
    pub interfaces: Vec<TypeExpr>,
    /// `sealed interface Shape permits Circle, Square`
    pub permits: Vec<TypeExpr>,
    pub fields: Vec<Rc<FieldDecl>>,
    /// Methods, constructors and operators.
    pub methods: Vec<Rc<FuncDecl>>,
    /// Field initialisers and `{ }` blocks, in the order they run.
    pub inits: Vec<Init>,
    pub nested: Vec<Rc<ClassDecl>>,
    pub constants: Vec<EnumConstant>,
    /// The `(int x, int y)` of a record.
    pub components: Vec<Param>,
    pub mods: Modifiers,
    /// Every name in the body. Those of variables around a local class become part of it.
    pub names: Vec<Sym>,
}

impl ClassDecl {
    pub fn empty(name: Sym, name_span: Span) -> ClassDecl {
        ClassDecl {
            kind: ClassKind::Class,
            name,
            name_span,
            type_params: Vec::new(),
            parent: None,
            interfaces: Vec::new(),
            permits: Vec::new(),
            fields: Vec::new(),
            methods: Vec::new(),
            inits: Vec::new(),
            nested: Vec::new(),
            constants: Vec::new(),
            components: Vec::new(),
            mods: Modifiers::default(),
            names: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Init {
    Field(Rc<FieldDecl>),
    Block { is_static: bool, body: Block },
}

#[derive(Debug)]
pub struct FieldDecl {
    pub name: Sym,
    pub name_span: Span,
    /// `None` for `var`.
    pub ty: Option<TypeExpr>,
    pub init: Option<Expr>,
    pub mods: Modifiers,
}

#[derive(Debug, Clone)]
pub struct EnumConstant {
    pub name: Sym,
    pub span: Span,
    pub args: Vec<Arg>,
    /// Methods this constant overrides.
    pub body: Option<Rc<ClassDecl>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Prim {
    Void,
    Boolean,
    Char,
    Byte,
    Short,
    Int,
    Long,
    Ubyte,
    Ushort,
    Uint,
    Ulong,
    Float,
    Double,
}

#[derive(Debug, Clone)]
pub struct TypeExpr {
    pub kind: TypeExprKind,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum TypeExprKind {
    Prim(Prim),
    /// `Point`, `List<int>`, `Map.Entry<K, V>`
    Named { path: Vec<Sym>, args: Vec<TypeExpr> },
    /// `Tree<int>.Node`: a class whose objects belong to one of the class before the dot.
    Inner { outer: Box<TypeExpr>, name: Sym, name_span: Span, args: Vec<TypeExpr> },
    /// `new ArrayList<>()`: the type arguments come from the context.
    Diamond { path: Vec<Sym> },
    /// `int[]`
    Array(Box<TypeExpr>),
    /// `int buffer[16]`: stored in place.
    Fixed(Box<TypeExpr>, Box<Expr>),
    /// `int*`, `volatile int*`
    Ptr(Box<TypeExpr>, bool),
    /// `(int, int) -> int`
    Fn(Vec<TypeExpr>, Box<TypeExpr>),
    /// `?`, `? extends T`, `? super T`
    /// `?`, `? extends T` or, if the flag is true, `? super T`.
    Wildcard(Option<Box<TypeExpr>>, bool),
}

/// The name of a value that the compiler has put aside. No program can write it.
pub const HIDDEN: &str = "hidden value";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
    /// `>>>`: shifts in zeros, whatever the sign.
    UShr,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

impl BinOp {
    pub fn text(self) -> &'static str {
        match self {
            BinOp::Add => "+",
            BinOp::Sub => "-",
            BinOp::Mul => "*",
            BinOp::Div => "/",
            BinOp::Rem => "%",
            BinOp::BitAnd => "&",
            BinOp::BitOr => "|",
            BinOp::BitXor => "^",
            BinOp::Shl => "<<",
            BinOp::Shr => ">>",
            BinOp::UShr => ">>>",
            BinOp::Eq => "==",
            BinOp::Ne => "!=",
            BinOp::Lt => "<",
            BinOp::Le => "<=",
            BinOp::Gt => ">",
            BinOp::Ge => ">=",
        }
    }

    pub fn is_comparison(self) -> bool {
        matches!(self, BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge)
    }

    pub fn is_shift(self) -> bool {
        matches!(self, BinOp::Shl | BinOp::Shr | BinOp::UShr)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UnOp {
    Neg,
    Plus,
    Not,
    BitNot,
    Deref,
    AddrOf,
}

impl UnOp {
    pub fn text(self) -> &'static str {
        match self {
            UnOp::Neg => "-",
            UnOp::Plus => "+",
            UnOp::Not => "!",
            UnOp::BitNot => "~",
            UnOp::Deref => "*",
            UnOp::AddrOf => "&",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum ExprKind {
    Int { value: u64, suffix: IntSuffix, decimal: bool },
    Float { value: f64, single: bool },
    Str(Rc<str>),
    Char(u32),
    Bool(bool),
    Null,
    Name(Sym),
    This,
    Super,
    /// An expression in parentheses, kept so that messages can tell `(a)` from `a`.
    Paren(Box<Expr>),
    Unary(UnOp, Box<Expr>),
    Binary(BinOp, Box<Expr>, Box<Expr>),
    /// `each a * each b`: the lists, and the calculation for one position. There, `each a` is the item of
    /// the list with the name `each a` at the position with the name `each place`. The last part is true
    /// if it is only there because an editor asks about something in it.
    Each { lists: Vec<(Sym, Span)>, body: Box<Expr>, is_asked: bool },
    /// `a == b within 0.1`: the comparison, and how far apart the two may be
    Within(Box<Expr>, Box<Expr>),
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
    /// `a ?? b`: `b` if `a` is `null`
    OrElse(Box<Expr>, Box<Expr>),
    /// `a ??= b`: sets `a` if it is `null`
    OrAssign(Box<Expr>, Box<Expr>),
    /// `a .= trim()`: the second part has the name `HIDDEN` for `a`
    Become(Box<Expr>, Box<Expr>),
    /// `a?.b.c()`: the second part has the name `HIDDEN` for `a`, and is left out if that is `null`
    IfPresent(Box<Expr>, Box<Expr>),
    /// condition, then, else
    Ternary(Box<Expr>, Box<Expr>, Box<Expr>),
    Assign { target: Box<Expr>, op: Option<BinOp>, value: Box<Expr> },
    IncDec { target: Box<Expr>, inc: bool, prefix: bool },
    Call { callee: Box<Expr>, type_args: Vec<TypeExpr>, args: Vec<Arg> },
    /// `list[i]`, or `matrix[row, col]`.
    Index(Box<Expr>, Vec<Expr>),
    Field { base: Box<Expr>, name: Sym, name_span: Span },
    Cast(TypeExpr, Box<Expr>),
    InstanceOf(Box<Expr>, Pattern),
    /// The condition in `while (auto next = queue.poll())`: true if there is a value, which then has a name.
    Found { ty: Option<TypeExpr>, name: Sym, name_span: Span, is_final: bool, value: Box<Expr> },
    New { ty: TypeExpr, args: Vec<Arg>, body: Option<Rc<ClassDecl>> },
    /// `outer.new Inner()`; the second part is a `New`.
    InnerNew(Box<Expr>, Box<Expr>),
    /// `new int[3][]` has one length and one more dimension.
    NewArray { elem: TypeExpr, dims: Vec<Expr>, extra_dims: usize },
    /// `new int[3](-1)` or `new ArrayList<int>[3]()`: the `NewArray`, and what each place starts with.
    NewFilled(Box<Expr>, Vec<Arg>),
    /// `new int[] {1, 2}`; the type is that of the whole array.
    ArrayLit(TypeExpr, Vec<Expr>),
    /// `{1, 2}` where the type comes from the declaration.
    ArrayInit(Vec<Expr>),
    /// `[1, 2]`: a list, or whatever else is expected and can hold the values.
    ListLit(Vec<Expr>),
    /// `["a": 1, "b": 2]`
    MapLit(Vec<(Expr, Expr)>),
    Lambda(Rc<Lambda>),
    MethodRef(Box<MethodRef>),
    Switch(Rc<Switch>),
    Sizeof(TypeExpr),
    /// `int.class` and `String[].class`
    ClassOf(TypeExpr),
    /// `default(T)`: what a field of that type holds at first.
    Default(TypeExpr),
}

#[derive(Debug, Clone)]
pub struct Arg {
    pub name: Option<(Sym, Span)>,
    pub value: Expr,
}

#[derive(Debug, Clone)]
pub struct MethodRef {
    /// `Type::name`; a plain name may turn out to be a variable instead. Without a type and a
    /// base, it is the name of a function: `list.filter(isEven)`.
    pub ty: Option<TypeExpr>,
    pub base: Option<Expr>,
    /// `Lists::<int>sorted`
    pub type_args: Vec<TypeExpr>,
    /// `new` for constructors.
    pub name: Sym,
}

impl MethodRef {
    /// Whether it is only the name of a function.
    pub fn is_function(&self) -> bool {
        self.ty.is_none() && self.base.is_none()
    }
}

#[derive(Debug, Clone)]
pub struct Lambda {
    pub params: Vec<Param>,
    pub body: LambdaBody,
}

#[derive(Debug, Clone)]
pub enum LambdaBody {
    Expr(Expr),
    Block(Block),
}

#[derive(Debug, Clone)]
pub struct Block {
    pub stmts: Vec<Stmt>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct Stmt {
    pub kind: StmtKind,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum StmtKind {
    Empty,
    Expr(Expr),
    Var(VarDecl),
    If { cond: Expr, then: Box<Stmt>, els: Option<Box<Stmt>> },
    While { cond: Expr, body: Box<Stmt> },
    DoWhile { body: Box<Stmt>, cond: Expr },
    /// `repeat (3) { ... }`
    Repeat { count: Expr, body: Box<Stmt> },
    For { init: Vec<Stmt>, cond: Option<Expr>, step: Vec<Expr>, body: Box<Stmt> },
    ForEach(Box<ForEach>),
    Switch(Rc<Switch>),
    Return(Option<Expr>),
    Break(Option<(Sym, Span)>),
    Continue(Option<(Sym, Span)>),
    Yield(Expr),
    Throw(Expr),
    Try(Box<Try>),
    Labeled(Sym, Box<Stmt>),
    Block(Block),
    Unsafe(Block),
    Synchronized(Expr, Block),
    Assert { cond: Expr, message: Option<Expr> },
    Class(Rc<ClassDecl>),
    Asm(Box<Asm>),
}

#[derive(Debug, Clone)]
pub struct VarDecl {
    pub is_final: bool,
    pub vars: Vec<Declarator>,
}

#[derive(Debug, Clone)]
pub struct Declarator {
    pub name: Sym,
    pub span: Span,
    /// The type including any `[]` after the name, as in `int a[]`.
    pub ty: Option<TypeExpr>,
    pub init: Option<Expr>,
    /// `auto& x = list[i];`: another name for a place that exists already.
    pub by_ref: bool,
}

#[derive(Debug, Clone)]
pub struct ForEach {
    /// `for (String key, int value : map)`, or the position in `for (int i, String s : list)`.
    pub first: Option<(Option<TypeExpr>, Sym, Span)>,
    pub ty: Option<TypeExpr>,
    /// `for (auto& x : list)`: changing `x` changes the list.
    pub by_ref: bool,
    pub name: Sym,
    pub name_span: Span,
    pub is_final: bool,
    pub iter: Expr,
    pub body: Stmt,
}

#[derive(Debug)]
pub struct Switch {
    pub subject: Expr,
    pub cases: Vec<Case>,
    pub span: Span,
}

#[derive(Debug)]
pub struct Case {
    pub labels: Vec<CaseLabel>,
    /// `case Circle c when c.radius > 10`
    pub guard: Option<Expr>,
    pub body: CaseBody,
    pub span: Span,
}

#[derive(Debug)]
pub enum CaseLabel {
    Default,
    Expr(Expr),
    Pattern(Pattern),
}

#[derive(Debug)]
pub enum CaseBody {
    /// `case 1:` runs on into the next case unless it breaks.
    Old(Vec<Stmt>),
    /// `case 1 -> value;`
    Expr(Expr),
    /// `case 1 -> { ... }` and `case 1 -> throw ...;`
    Stmt(Stmt),
}

#[derive(Debug, Clone)]
pub enum Pattern {
    /// `Circle c` or just `Circle`
    Type { ty: TypeExpr, name: Option<(Sym, Span)>, is_final: bool },
    /// `Point(int x, var y)`
    Record { ty: TypeExpr, parts: Vec<Pattern>, span: Span },
    /// `var x`, inside a record pattern.
    Var(Sym, Span, bool),
}

#[derive(Debug, Clone)]
pub struct Try {
    pub resources: Vec<Declarator>,
    pub body: Block,
    pub catches: Vec<Catch>,
    pub finally: Option<Block>,
}

#[derive(Debug, Clone)]
pub struct Catch {
    /// `catch (A | B e)` has two types.
    pub types: Vec<TypeExpr>,
    pub name: Sym,
    pub name_span: Span,
    pub is_final: bool,
    pub body: Block,
}

/// `asm("template" : outputs : inputs : clobbers)`, as in GCC and Clang.
#[derive(Debug, Clone)]
pub struct Asm {
    pub template: String,
    pub outputs: Vec<(Rc<str>, Expr)>,
    pub inputs: Vec<(Rc<str>, Expr)>,
    pub clobbers: Vec<Rc<str>>,
}

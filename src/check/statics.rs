//! Variables that are declared outside of functions: global variables, static fields and the
//! constants of enums.

use super::*;
use crate::ast::{ExprKind as Ast, Init};
use crate::ir::{Expr, ExprKind, InitId, Stmt, StmtKind};
use crate::parser::strip_parens;

/// What a global variable was declared as.
#[derive(Clone)]
pub(crate) enum Value {
    Field(Rc<ast::FieldDecl>),
    /// The enum and the position of the constant in it.
    Constant(Rc<ast::ClassDecl>, usize),
}

pub(crate) struct GlobalDecl {
    pub value: Value,
    /// Where its type and value are looked up.
    pub env: Env,
    /// The class it is a static field of.
    pub class: Option<ClassTemplateId>,
    pub is_final: bool,
    state: Progress,
}

/// Whether a static field gets its value apart from its class: programs that do not use it do
/// not need the code for that.
fn is_separate(value: &Value) -> bool {
    matches!(value, Value::Field(f) if f.mods.attr("Separate").is_some())
}

impl<'a> Checker<'a> {
    pub(crate) fn declare_global(
        &mut self,
        value: Value,
        env: Env,
        class: Option<ClassTemplateId>,
    ) -> GlobalId {
        let in_interface = env.class.is_some_and(|c| self.class(c).kind == ClassKind::Interface);
        let (name, span, is_final, is_volatile) = match &value {
            Value::Field(f) => {
                (f.name, f.name_span, f.mods.is_final || in_interface, f.mods.is_volatile)
            }
            Value::Constant(decl, i) => (decl.constants[*i].name, decl.constants[*i].span, true, false),
        };
        let name = match class {
            Some(c) => format!("{}.{name}", self.class_templates[c.0 as usize].name),
            None => name.to_string(),
        };
        self.globals.push(ir::Global { name, ty: Ty::ERROR, value: None, init: None, is_volatile, span });
        self.global_decls.push(GlobalDecl { value, env, class, is_final, state: Progress::Todo });
        GlobalId(self.globals.len() as u32 - 1)
    }

    pub(crate) fn global_decl(&self, id: GlobalId) -> &GlobalDecl {
        &self.global_decls[id.0 as usize]
    }

    /// Works out the type of a variable, and its value if that is known without running code.
    fn check_global(&mut self, id: GlobalId) {
        let decl = &mut self.global_decls[id.0 as usize];
        let span = self.globals[id.0 as usize].span;
        match decl.state {
            Progress::Done => return,
            Progress::Running => {
                if self.globals[id.0 as usize].ty.is_error() {
                    let name = self.globals[id.0 as usize].name.clone();
                    self.error(span, format!("the value of `{name}` depends on itself"));
                }
                return;
            }
            Progress::Todo => decl.state = Progress::Running,
        }
        let env = decl.env.clone();
        match decl.value.clone() {
            Value::Constant(..) => {
                self.globals[id.0 as usize].ty = self.class(env.class.unwrap()).ty;
            }
            Value::Field(f) => {
                let ty = f.ty.as_ref().map(|t| self.in_env(env.clone(), |c| c.resolve_stored_type(t, false)));
                self.globals[id.0 as usize].ty = ty.unwrap_or(Ty::ERROR);
                let is_simple = ty.is_some_and(|t| t.is_prim() || t == Ty::STRING || self.types.is_ptr(t));
                match &f.init {
                    None if ty.is_none() => {
                        self.report(
                            Diagnostic::error(span, format!("`var {}` needs a value", f.name))
                                .help("without one, write the type of the variable"),
                        );
                    }
                    Some(init) if ty.is_none() || (is_simple && may_be_constant(init)) => {
                        let value = self.in_env(env, |c| {
                            c.enter(Some(Ty::VOID));
                            let value = match ty {
                                Some(ty) => c.first_value(&f, init, ty),
                                None => c.initial_value(init),
                            };
                            c.leave(Vec::new(), Vec::new());
                            value
                        });
                        let is_known = f.mods.is_final || self.is_set_first(id, f.name);
                        let global = &mut self.globals[id.0 as usize];
                        global.ty = value.ty;
                        global.value = value.as_const().filter(|_| is_known).cloned();
                    }
                    _ => {}
                }
            }
        }
        self.global_decls[id.0 as usize].state = Progress::Done;
    }

    /// Prepares a variable for use: its type is known, and so is the code that sets it.
    pub(crate) fn use_global(&mut self, id: GlobalId) {
        self.check_global(id);
        if self.globals[id.0 as usize].init.is_some() {
            return;
        }
        let decl = &self.global_decls[id.0 as usize];
        let init = match (decl.class, &decl.value) {
            (Some(class), v) if !is_separate(v) => self.class_init(class),
            (_, Value::Field(f)) if f.init.is_some() && self.globals[id.0 as usize].value.is_none() => {
                let name = self.globals[id.0 as usize].name.clone();
                Some(self.add_init(name, f.name_span, None, None, Origin::Global(id)))
            }
            _ => None,
        };
        self.globals[id.0 as usize].init = init;
    }

    /// Whether no code of the class can run before the variable gets its first value.
    fn is_set_first(&self, id: GlobalId, name: Sym) -> bool {
        let Some(class) = self.global_decls[id.0 as usize].class else { return true };
        let ast = &self.class_templates[class.0 as usize].ast;
        let before = ast.inits.iter().take_while(|i| !matches!(i, Init::Field(f) if f.name == name));
        ast.constants.is_empty()
            && before.into_iter().all(|i| match i {
                Init::Block { is_static, .. } => !is_static,
                Init::Field(f) => !f.mods.is_static || f.init.as_ref().is_none_or(may_be_constant),
            })
    }

    fn add_init(
        &mut self,
        name: String,
        span: Span,
        class: Option<ClassTemplateId>,
        parent: Option<InitId>,
        origin: Origin,
    ) -> InitId {
        let class = class.map(|c| c.0);
        let func = ir::Func {
            name: name.clone(),
            linkage: ir::Linkage::Eer,
            params: Vec::new(),
            has_this: false,
            changes_this: false,
            c_variadic: false,
            ret: Ty::VOID,
            body: None,
            span,
            is_std: self.sources.is_std(span),
            inline: false,
            unchecked: false,
            class,
            class_init: None,
            has_effects: false,
        };
        let func = self.add_func(func, origin);
        self.inits.push(ir::Init { class, name, func, parent });
        InitId(self.inits.len() as u32 - 1)
    }

    /// The code that sets the static fields of a class, if there has to be any.
    pub(crate) fn class_init(&mut self, id: ClassTemplateId) -> Option<InitId> {
        let t = &self.class_templates[id.0 as usize];
        if let Some(init) = t.init {
            return init;
        }
        let (ast, raw) = (t.ast.clone(), t.raw);
        let is_interface = ast.kind == ClassKind::Interface;
        let mut needed = !ast.constants.is_empty();
        for init in &ast.inits {
            needed |= match init {
                Init::Block { is_static, .. } => *is_static,
                Init::Field(f) if f.mods.attr("Separate").is_some() => false,
                Init::Field(f) if f.mods.is_static || is_interface => match &f.init {
                    Some(init) if may_be_constant(init) => {
                        let global = self.class_templates[id.0 as usize].statics[&f.name];
                        self.check_global(global);
                        self.globals[global.0 as usize].value.is_none()
                    }
                    init => init.is_some(),
                },
                _ => false,
            };
        }
        let parent = self.supertypes(raw).get(1).copied();
        let parent = parent.filter(|p| self.class(*p).kind != ClassKind::Interface);
        let parent = parent.and_then(|p| self.class_init(self.class(p).template));
        // Constants that refer to each other can lead back here.
        if let Some(init) = self.class_templates[id.0 as usize].init {
            return init;
        }
        let init = if needed {
            let name = self.class_templates[id.0 as usize].name.clone();
            let init = self.add_init(name, ast.name_span, Some(id), parent, Origin::Statics(id));
            for global in self.class_templates[id.0 as usize].statics.values() {
                if is_separate(&self.global_decls[global.0 as usize].value) {
                    continue;
                }
                self.globals[global.0 as usize].init = Some(init);
            }
            Some(init)
        } else {
            parent
        };
        self.class_templates[id.0 as usize].init = Some(init);
        init
    }

    pub(super) fn check_global_init(&mut self, func: FuncId, id: GlobalId) {
        let decl = self.global_decl(id);
        let env = decl.env.clone();
        let Value::Field(f) = decl.value.clone() else { return };
        let Some(init) = &f.init else { return };
        let ty = self.globals[id.0 as usize].ty;
        let body = self.in_env(env, |c| {
            c.enter(Some(Ty::VOID));
            let value = c.first_value(&f, init, ty);
            let code = vec![set_global(id, value)];
            c.leave(Vec::new(), code)
        });
        self.funcs[func.0 as usize].body = Some(body);
    }

    pub(super) fn check_statics(&mut self, func: FuncId, id: ClassTemplateId) {
        let t = &self.class_templates[id.0 as usize];
        let (ast, raw) = (t.ast.clone(), t.raw);
        let is_interface = ast.kind == ClassKind::Interface;
        let body = self.in_env(self.class_env(raw), |c| {
            c.enter(Some(Ty::VOID));
            c.cx().constructs = Some(raw);
            let mut code = Vec::new();
            for (i, constant) in ast.constants.iter().enumerate() {
                let global = c.class_templates[id.0 as usize].statics[&constant.name];
                c.check_global(global);
                if let Some(value) = c.enum_constant(raw, constant, i) {
                    code.push(set_global(global, value));
                }
            }
            for init in &ast.inits {
                match init {
                    Init::Field(f) if f.mods.is_static || is_interface => {
                        let Some(init) = f.init.as_ref().filter(|_| f.mods.attr("Separate").is_none()) else {
                            continue;
                        };
                        let global = c.class_templates[id.0 as usize].statics[&f.name];
                        c.check_global(global);
                        if c.globals[global.0 as usize].value.is_none() {
                            let ty = c.globals[global.0 as usize].ty;
                            let value = c.first_value(f, init, ty);
                            code.push(set_global(global, value));
                        }
                    }
                    Init::Block { is_static: true, body } => {
                        let inner = c.scoped(|c| c.stmts(&body.stmts));
                        code.push(Stmt { kind: StmtKind::Block(None, inner), span: body.span });
                    }
                    _ => {}
                }
            }
            c.leave(Vec::new(), code)
        });
        self.funcs[func.0 as usize].body = Some(body);
    }

    /// `RED("#f00") { ... }`: creates the object for one constant.
    fn enum_constant(&mut self, raw: ClassId, constant: &ast::EnumConstant, index: usize) -> Option<Expr> {
        let span = constant.span;
        let ty = self.class(raw).ty;
        let mut class = raw;
        if let Some(body) = &constant.body {
            let name = format!("{}.{}", self.class_template(raw).name, constant.name);
            let id = self.add_class(body, name, self.env.clone(), false, Some(ty), Vec::new());
            class = self.class_templates[id.0 as usize].raw;
        }
        let mut new = self.construct(class, &constant.args, None, span)?;
        if let ExprKind::New(new) = &mut new.kind {
            let name = ir::Const::Str(Rc::from(constant.name.as_str()));
            for (field, value, ty) in
                [("name", name, Ty::STRING), ("ordinal", ir::Const::Int(index as i128), Ty::INT)]
            {
                let (owner, i) = self.find_field(raw, Sym::new(field))?;
                new.presets.push((owner, i, Expr::constant(value, ty, span)));
            }
        }
        Some(self.coerce(new, ty))
    }
}

fn set_global(id: GlobalId, value: Expr) -> Stmt {
    let (ty, span) = (value.ty, value.span);
    let place = Expr::new(ExprKind::Global(id), ty, span);
    let set = Expr::new(ExprKind::Assign(Box::new(place), Box::new(value)), ty, span);
    Stmt { kind: StmtKind::Expr(set), span }
}

/// False if a value is certainly not known before the program runs.
pub(super) fn may_be_constant(e: &ast::Expr) -> bool {
    match &strip_parens(e).kind {
        Ast::Int { .. } | Ast::Float { .. } | Ast::Str(_) | Ast::Char(_) | Ast::Bool(_) => true,
        Ast::Name(_) | Ast::Sizeof(_) | Ast::ClassOf(_) | Ast::Default(_) => true,
        Ast::Field { base, .. } => may_be_constant(base),
        Ast::Unary(_, a) | Ast::Cast(_, a) => may_be_constant(a),
        Ast::Binary(_, a, b) | Ast::And(a, b) | Ast::Or(a, b) => may_be_constant(a) && may_be_constant(b),
        Ast::Ternary(a, b, c) => [a, b, c].into_iter().all(|e| may_be_constant(e)),
        _ => false,
    }
}

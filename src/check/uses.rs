//! What every name in a program means, for "find all uses" and "rename". The checker notes each
//! name together with the place where the thing is declared. Two names mean the same thing if they
//! have the same declaration, or declarations that belong together, such as those of a method and
//! of the one that overrides it.

use super::*;
use crate::ast::FuncKind;

/// The names that were found so far, each with the place of its declaration.
#[derive(Default)]
pub struct Uses {
    pub found: Vec<(Span, Span)>,
    /// What was noted while something was tried out. It counts where nothing better is known.
    tried: Vec<(Span, Span)>,
    /// Names of references. What they stand for is checked in their place.
    references: HashMap<Span, Span>,
    /// Declarations that always have the same name.
    pub same: Vec<(Span, Span)>,
    /// Functions that have the name of one in C.
    pub native: Vec<Span>,
    /// Where something is declared that other files can use.
    pub shared: Vec<Span>,
}

impl Uses {
    pub(super) fn undo(&mut self, to: usize) {
        self.tried.extend(self.found.drain(to..));
    }
}

fn is_word(c: char) -> bool {
    c == '_' || c == '$' || c.is_alphanumeric()
}

impl<'a> Checker<'a> {
    pub(crate) fn finds_uses(&self) -> bool {
        self.ask.as_ref().is_some_and(|a| a.question == Question::Uses)
    }

    fn uses(&mut self) -> &mut Uses {
        &mut self.ask.as_mut().unwrap().uses
    }

    /// Notes that the name at `at` means what is declared there. `at` can also be `a.b.name` or
    /// `Type::name`. Code that the compiler makes has no names of its own.
    pub(crate) fn note_use(&mut self, at: Span, declared: Span) {
        if !self.finds_uses() || at == Span::default() || declared == Span::default() || self.sources.is_std(at) {
            return;
        }
        let (text, name) = (self.sources.text_of(at), self.sources.text_of(declared));
        if name.is_empty() || !name.chars().all(is_word) {
            return;
        }
        let Some(before) = text.strip_suffix(name) else { return };
        if !before.is_empty() && !before.trim_end().ends_with(['.', ':', '>']) {
            return;
        }
        let at = Span { lo: at.hi - name.len() as u32, ..at };
        self.uses().found.push((at, declared));
    }

    /// Notes the name of a reference, as made by `auto& x = values[0];`.
    pub(crate) fn note_reference(&mut self, at: Span, declared: Span) {
        if self.finds_uses() && !self.sources.is_std(at) {
            self.uses().references.insert(at, declared);
        }
    }

    /// Notes that two declarations have the same name. The ones that the compiler made have the
    /// place of something else, such as the record.
    fn note_same(&mut self, name: Sym, a: Span, b: Span) {
        if a != b && [a, b].iter().all(|s| self.sources.text_of(*s) == name.as_str()) {
            self.uses().same.push((a, b));
        }
    }

    /// Notes the names of a type such as `Map.Entry<K, V>`.
    pub(crate) fn note_type(&mut self, path: &[Sym], at: Span) {
        if !self.finds_uses() || at == Span::default() || self.sources.is_std(at) {
            return;
        }
        let text = self.sources.text_of(at);
        let (mut from, mut places) = (0, Vec::new());
        for name in path {
            // `import static a.B;` begins with other words.
            let Some(start) = text[from..].match_indices(name.as_str()).map(|(i, _)| from + i).find(|i| {
                let end = i + name.as_str().len();
                !text[..*i].ends_with(is_word) && !text[end..].starts_with(is_word)
            }) else {
                return;
            };
            from = start + name.as_str().len();
            places.push(Span { lo: at.lo + start as u32, hi: at.lo + from as u32, ..at });
        }
        for (i, place) in places.into_iter().enumerate() {
            let declared = match self.find_type(&path[..=i]) {
                Some(TypeName::Class(id, _)) => self.class_templates[id.0 as usize].ast.name_span,
                Some(TypeName::Param(_)) => self.type_param_span(path[i]),
                None => continue,
            };
            self.note_use(place, declared);
        }
    }

    fn note_types(&mut self, types: &[ast::TypeExpr]) {
        for t in types {
            match &t.kind {
                ast::TypeExprKind::Named { path, args } => {
                    // Only the names before the type arguments.
                    self.note_type(path, t.span);
                    self.note_types(args);
                }
                ast::TypeExprKind::Inner { outer, args, .. } => {
                    self.note_types(std::slice::from_ref(outer));
                    self.note_types(args);
                }
                _ => {}
            }
        }
    }

    /// Where a type parameter is declared that can be used here.
    fn type_param_span(&mut self, name: Sym) -> Span {
        let mut env = self.env.clone();
        loop {
            let mut names = env.names.as_ref();
            while let Some(n) = names {
                if n.name == name {
                    return n.span;
                }
                names = n.next.as_ref();
            }
            let Some(c) = env.class else { return Span::default() };
            let outer = self.class(c).outer;
            let template = self.class_template(c);
            if let Some(p) = template.ast.type_params.iter().find(|p| p.name == name) {
                return p.span;
            }
            env = Env { class: outer, ..template.env.clone() };
        }
    }

    /// Notes the names of arguments, as in `f(size = 3)`.
    pub(crate) fn note_arguments(&mut self, id: TemplateId, args: &[ast::Arg]) {
        if self.finds_uses() {
            let ast = self.template(id).ast.clone();
            for (name, at) in args.iter().filter_map(|a| a.name) {
                if let Some(p) = ast.params.iter().find(|p| p.name == name) {
                    self.note_use(at, p.span);
                }
            }
        }
    }

    /// Notes what imports mean. This only works before other code is checked.
    pub(crate) fn note_imports(&mut self, modules: &[(u32, ast::Module)]) {
        if !self.finds_uses() {
            return;
        }
        let programs = modules.iter().filter(|m| !self.sources.file(m.0).is_std);
        for (i, (_, module)) in programs.enumerate() {
            self.env = Env { file: i + 1, ..Env::default() };
            self.in_import = true;
            for import in &module.imports {
                let is_class = |c: &mut Self, s: Sym| matches!(c.find_type(&[s]), Some(TypeName::Class(..)));
                let first = import.path.iter().position(|s| s.as_str().starts_with(char::is_uppercase));
                let first = first.or_else(|| import.path.iter().position(|s| is_class(self, *s)));
                let count = import.path.len() - import.path.last().is_some_and(|l| l.as_str() == "*") as usize;
                let Some(first) = first.filter(|f| *f < count) else { continue };
                // The last name can be that of a member.
                self.note_type(&import.path[first..count], import.span);
                let (name, class) = (import.path[count - 1], &import.path[first..count - 1]);
                if !import.is_static || class.is_empty() {
                    continue;
                }
                let Some(TypeName::Class(id, _)) = self.find_type(class) else { continue };
                let class = self.class_templates[id.0 as usize].raw;
                if let Some(id) = self.find_static(class, name) {
                    self.note_use(import.span, self.globals[id.0 as usize].span);
                }
                for m in self.static_methods(class, name) {
                    // One name can stand for several functions, which do not have to belong together.
                    self.note_use(import.span, self.template(m).ast.name_span);
                }
            }
            self.in_import = false;
        }
        self.env = Env::default();
    }

    /// Notes everything that is declared, and which declarations belong together.
    pub(crate) fn finish_uses(&mut self) {
        let mut shared = Vec::new();
        for g in &self.globals {
            shared.push(g.span);
        }
        for t in &self.templates {
            if t.ast.kind != FuncKind::Operator {
                shared.push(t.ast.name_span);
            }
            shared.extend(t.ast.params.iter().map(|p| p.span));
        }
        for t in &self.class_templates {
            shared.push(t.ast.name_span);
            shared.extend(t.ast.components.iter().map(|c| c.span));
        }
        for c in &self.classes {
            shared.extend(c.fields.iter().map(|f| f.span));
        }
        let params: Vec<Span> = (self.templates.iter().flat_map(|t| &t.ast.type_params))
            .chain(self.class_templates.iter().flat_map(|t| &t.ast.type_params))
            .map(|p| p.span)
            .collect();
        shared.retain(|s| *s != Span::default() && !self.sources.is_std(*s));
        for s in shared.iter().chain(&params) {
            self.note_use(*s, *s);
        }
        let is_named = |t: &&Template| t.ast.mods.attrs.iter().any(|a| a.name.as_str() == "Symbol");
        let native = self.templates.iter().filter(|t| t.ast.mods.is_native && !is_named(t));
        let native = native.map(|t| t.ast.name_span).collect();
        self.uses().native = native;
        self.uses().shared = shared;

        for i in 0..self.templates.len() {
            let t = &self.templates[i];
            if !t.ast.throws.is_empty() && t.env.file != STD {
                let (ast, mut env) = (t.ast.clone(), t.env.clone());
                for p in &ast.type_params {
                    env.declare(p.name, p.span, TypeName::Param(Ty::ERROR));
                }
                self.in_env(env, |s| s.note_types(&ast.throws));
            }
        }
        for i in 0..self.class_templates.len() {
            let t = &self.class_templates[i];
            let (ast, raw) = (t.ast.clone(), t.raw);
            if t.env.file == STD {
                continue;
            }
            let env = self.class_env(raw);
            self.in_env(env, |s| s.note_types(&ast.permits));
            let usual = self.usual_class(ClassTemplateId(i as u32));
            for m in self.members(usual).methods.clone() {
                let own = self.template(m).ast.clone();
                if own.kind == FuncKind::Constructor {
                    self.note_same(ast.name, own.name_span, ast.name_span);
                }
                // The accessor of a record.
                let component = ast.components.iter().find(|c| c.name == own.name && own.params.is_empty());
                if let Some(c) = component {
                    self.note_same(c.name, own.name_span, c.span);
                }
            }
        }
        for i in 0..self.templates.len() {
            for (case, own) in &self.templates[i].ast.clone().cases {
                self.note_use(*case, *own);
            }
        }
        for i in 0..self.classes.len() {
            let c = ClassId(i as u32);
            if self.class_template(c).env.file != STD {
                self.note_overriding(c);
            }
        }
        // Declarations are checked when they are first needed, which can be while something is tried.
        let uses = self.uses();
        let known: HashSet<Span> = uses.found.iter().map(|u| u.0).collect();
        let more = std::mem::take(&mut uses.tried).into_iter().filter(|u| !known.contains(&u.0));
        uses.found.extend(more);
        let references = std::mem::take(&mut uses.references);
        uses.found.retain(|u| !references.contains_key(&u.0));
        uses.found.extend(references);
        let mut seen = HashSet::new();
        uses.found.retain(|u| seen.insert(*u));
        uses.same.retain(|u| seen.insert(*u));
    }

    /// Methods of a class and its parents with the same name and parameters are versions of one.
    fn note_overriding(&mut self, c: ClassId) {
        let mut first: HashMap<(Sym, Vec<Ty>), Span> = HashMap::new();
        for s in self.supertypes(c).iter().copied() {
            for m in self.members(s).methods.clone() {
                let ast = self.template(m).ast.clone();
                if ast.kind != FuncKind::Normal || s != c && ast.mods.vis == ast::Visibility::Private {
                    continue;
                }
                let params = self.signature(m).params.clone();
                match first.entry((ast.name, params)) {
                    std::collections::hash_map::Entry::Occupied(e) => {
                        let other = *e.get();
                        self.note_same(ast.name, other, ast.name_span);
                    }
                    std::collections::hash_map::Entry::Vacant(e) => {
                        e.insert(ast.name_span);
                    }
                }
            }
        }
    }
}

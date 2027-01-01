//! Answers for editors: what could be written at some place, what a name means, and what a call
//! takes. The program is checked as always. For suggestions, the name that is still missing is
//! replaced by `MARK`, which nothing is called, and where the checker would complain about it, it
//! lists what there is instead.

use super::*;
use crate::ast::{Arg, ExprKind as Ast, FuncKind, Visibility};
use crate::parser::strip_parens;

/// Stands for the name that somebody is about to write.
pub const MARK: &str = "$here";

pub(crate) fn is_mark(name: Sym) -> bool {
    name.as_str() == MARK
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Question {
    Suggest {
        /// The name follows `new`.
        is_new: bool,
        /// Nothing else is left to try, so names of types are better than nothing.
        is_last: bool,
    },
    Explain,
    Call,
    /// What all names mean.
    Uses,
}

/// Something that could be written.
#[derive(Clone, Debug)]
pub struct Suggestion {
    pub name: String,
    pub kind: &'static str,
    pub detail: String,
    pub doc: String,
    /// For functions: whether any version of it takes arguments.
    pub takes: Option<bool>,
    /// What is more likely to be meant has a lower number.
    pub rank: u8,
}

#[derive(Clone, Debug)]
pub struct Explanation {
    pub text: String,
    pub doc: String,
    /// The name it is about.
    pub at: Span,
    pub declared: Option<Span>,
}

/// A function that a call can mean.
#[derive(Clone, Debug)]
pub struct Signature {
    pub text: String,
    /// The parts of the text with the parameters, in bytes.
    pub params: Vec<std::ops::Range<usize>>,
    pub names: Vec<String>,
    pub is_variadic: bool,
    pub doc: String,
}

/// A question about a place in the program, and what was found out so far.
pub struct Ask {
    pub question: Question,
    pub file: u32,
    /// For calls, where the `(` is.
    pub offset: u32,
    pub is_answered: bool,
    pub suggestions: Vec<Suggestion>,
    pub explanation: Option<Explanation>,
    pub signatures: Vec<Signature>,
    pub uses: Uses,
    /// The size of the call that they belong to.
    width: u32,
}

impl Ask {
    pub fn new(question: Question, file: u32, offset: u32) -> Ask {
        Ask {
            question,
            file,
            offset,
            is_answered: false,
            suggestions: Vec::new(),
            explanation: None,
            signatures: Vec::new(),
            uses: Uses::default(),
            width: u32::MAX,
        }
    }

    fn covers(&self, span: Span) -> bool {
        span.file == self.file && span.lo < span.hi && span.lo <= self.offset && self.offset <= span.hi
    }

    fn add(&mut self, new: Suggestion) {
        match self.suggestions.iter_mut().find(|s| s.name == new.name && s.kind == new.kind) {
            Some(old) => *old = new,
            None => self.suggestions.push(new),
        }
    }
}

const TYPE_WORDS: &str = "boolean byte char double int long string void auto var";
const DECLARING: &str = "abstract class enum extends final implements import interface private protected public record \
    sealed static struct unsafe";
const CODE_WORDS: &str = "break case catch continue do else false final finally for if instanceof new null return super \
    switch this throw true try unsafe while";

/// Classes and methods of the standard library that only it uses.
const INTERNAL: &str = "Math Objects StrictMath System AbstractEntry ActionTask Activation AnyFuture AnyTree Arrays ArraySource BackWalk BadRequest Bins Both \
    CartModel ClassStats Clocks Codes Collections CollectionSource Connection CopyWalk CsvReader Disk DistinctSource DoubleTotals Gathered IntTotals LongTotals \
    Division DropWhileSource Eigen Failure FilterSource FixedCollection FixedEntry FixedList FixedMap FixedSet \
    FixedWalk FlatSource Fn0 Fn1 Fn2 Fn3 FormulaLoss Globals GradientStats HalfRows Holder HttpText Inspector input InputBytes IteratorSource JoinSource \
    JsonParser JsonReader JsonScanner Labels Layer Lbfgs LineSource LinearSolver ListPlaces ListSource ListWalk LockCondition NearestFirst Neighbors CellNumbers PlaceNumbers Searches MemoFour MemoMap MemoPair MemoRow MemoTable MemoTables MemoTriple \
    LockedQueue Locks LongNumber LongRangeSource MadeSource MapKeys MapSet MapSource MapValues ModelBytes ModelFile \
    ModelStore ModelText ModelTextReader ParallelLoop ParallelSource PartSource PeekSource RangeSource Rate \
    RegexAtomic RegexCheck RegexChoice RegexEnd RegexJoin RegexLook RegexLoop RegexLoopStart RegexMark RegexNode \
    RegexParser RegexPart RegexRepeat RegexRun RegexSet RepeatSource ReportingTask ReversedList Rng RoundAction \
    RoundTest RowLoss RowStats SameKey ScheduledRun ScheduledTask SetFromMap Sockets SortedSource Source \
    SourceIterator Split SplitPoint Storable SubList SynchronizedCollection SynchronizedList SynchronizedMap \
    SynchronizedSet TakeWhileSource Text TimeParts Trace Tree TreeBuilder TreeEnd TreeEntries TreeEntryWalk \
    TreeKeyWalk TreeKeys TreeModel TreeNode TreePart TreeValueWalk TreeValues TreeWalk WalkEnumeration Web WritingEntry \
    addCloser fixedCollection";

/// What the functions that the compiler knows itself look like.
const BUILT_IN: [(&str, &str, &str); 3] = [
    ("print", "void print(... values, String sep = \" \", String end = \"\\n\")", "Prints any number of values, with spaces between them, and ends the line."),
    ("input", "T input(String question = \"\")", "Reads what the user types, as the type that is needed: `int age = input(\"Age? \");`"),
    ("fromJson", "T fromJson(String json)", "Turns JSON into an object of the type that is needed: `Player p = fromJson(text);`"),
];

impl<'a> Checker<'a> {
    fn suggests(&self) -> bool {
        matches!(self.ask, Some(Ask { question: Question::Suggest { .. }, .. }))
    }

    pub(crate) fn add_suggestion(&mut self, s: Suggestion) {
        if let Some(ask) = &mut self.ask {
            ask.is_answered = true;
            ask.add(s);
        }
    }

    fn add_words(&mut self, words: &str) {
        for word in words.split_whitespace() {
            let (detail, doc) = (String::new(), String::new());
            self.add_suggestion(Suggestion { name: word.into(), kind: "keyword", detail, doc, takes: None, rank: 6 });
        }
    }

    /// The place needs a new name, which nobody can guess.
    pub(crate) fn no_suggestions(&mut self) {
        if let Some(ask) = &mut self.ask {
            ask.is_answered = true;
            ask.suggestions.clear();
        }
    }

    // ----- comments -----

    /// The comment above a declaration.
    fn doc(&self, name: Span) -> String {
        let text = &self.sources.file(name.file).text;
        let start = text[..name.lo as usize].rfind('\n').map_or(0, |i| i + 1);
        let line = &text[start..name.lo as usize];
        if line.contains(['{', ';']) || line.matches('(').count() > line.matches(')').count() {
            return String::new();
        }
        let mut lines: Vec<&str> = Vec::new();
        let mut is_block = false;
        for line in text[..start].lines().rev() {
            let line = line.trim();
            if is_block {
                is_block = !line.starts_with("/*");
                lines.push(line.trim_start_matches(['/', '*']).trim());
                if !is_block {
                    break;
                }
            } else if lines.is_empty() && line.starts_with("/*") && line.ends_with("*/") {
                lines.push(line.trim_matches(['/', '*']).trim());
                break;
            } else if lines.is_empty() && line.ends_with("*/") {
                is_block = true;
                lines.push(line.trim_matches(['/', '*']).trim());
            } else if line.starts_with("//") && !line.contains("-----") {
                lines.push(line.trim_start_matches('/').trim());
            } else if !(lines.is_empty() && line.starts_with('@')) {
                break;
            }
        }
        lines.reverse();
        lines.join("\n").trim().to_string()
    }

    /// The comment above a function, unless the function was made by the compiler.
    fn function_doc(&self, id: TemplateId) -> String {
        let ast = &self.template(id).ast;
        if self.sources.text_of(ast.name_span) != ast.name.as_str() {
            return String::new();
        }
        self.doc(ast.name_span)
    }

    // ----- suggestions -----

    fn suggest_function(&mut self, id: TemplateId, kind: &'static str, rank: u8) {
        let ast = self.template(id).ast.clone();
        let name = ast.name.as_str();
        if name.contains('$') || INTERNAL.split_whitespace().any(|n| n == name) {
            return;
        }
        // Every object has these, so they are hardly ever news.
        let is_usual = matches!(name, "equals" | "hashCode" | "clone" | "getClass" | "notify" | "notifyAll" | "wait");
        let rank = if is_usual && kind == "method" { 8 } else { rank };
        let mut detail = self.describe(id);
        let mut doc = self.function_doc(id);
        let mut takes = !ast.params.is_empty();
        let old = self.ask.iter().flat_map(|a| &a.suggestions).find(|s| s.name == name && s.kind == kind);
        if let Some(old) = old {
            // Another version of the same function.
            if old.detail.split('\n').any(|d| d == detail) {
                return;
            }
            detail = format!("{}\n{detail}", old.detail);
            takes |= old.takes == Some(true);
            if !old.doc.is_empty() {
                doc = old.doc.clone();
            }
        }
        self.add_suggestion(Suggestion { name: name.into(), kind, detail, doc, takes: Some(takes), rank });
    }

    fn suggest_variable(&mut self, name: &str, kind: &'static str, ty: Ty, doc: String, rank: u8) {
        if name.contains(['$', ' ']) || name == "grown" {
            return;
        }
        let detail = if ty.is_error() { name.to_string() } else { format!("{} {name}", self.show(ty)) };
        self.add_suggestion(Suggestion { name: name.into(), kind, detail, doc, takes: None, rank });
    }

    fn suggest_global(&mut self, name: Sym, id: GlobalId, rank: u8) {
        let decl = self.global_decl(id);
        let (kind, vis) = match &decl.value {
            statics::Value::Constant(..) => ("constant", Visibility::Public),
            statics::Value::Field(f) => ("field", f.mods.vis),
        };
        let is_visible = match decl.class {
            Some(class) => self.may_use(self.class_templates[class.0 as usize].raw, vis),
            None => vis != Visibility::Private || decl.env.file == self.env.file,
        };
        if is_visible && !is_mark(name) {
            self.use_global(id);
            let g = &self.globals[id.0 as usize];
            let (ty, span) = (g.ty, g.span);
            let doc = self.doc(span);
            self.suggest_variable(name.as_str(), kind, ty, doc, rank);
        }
    }

    /// The members of a class: those of its objects, those of the class itself, or both.
    fn suggest_members(&mut self, c: ClassId, of_object: bool, of_class: bool, rank: u8) {
        for s in self.supertypes(c).iter().copied() {
            let rank = if s == ClassId::OBJECT && c != s { 8 } else { rank };
            if of_object {
                for f in self.members(s).fields.clone() {
                    if self.may_use(s, f.vis) {
                        let doc = self.doc(f.span);
                        self.suggest_variable(f.name.as_str(), "field", f.ty, doc, rank);
                    }
                }
            }
            if of_class {
                let statics: Vec<(Sym, GlobalId)> = self.class_template(s).statics.iter().map(|(n, g)| (*n, *g)).collect();
                for (name, id) in statics {
                    self.suggest_global(name, id, rank);
                }
            }
            for m in self.members(s).methods.clone() {
                let t = self.template(m);
                let is_wanted = if t.is_static { of_class } else { of_object };
                if is_wanted && t.ast.kind == FuncKind::Normal && self.may_use(s, t.ast.mods.vis) {
                    self.suggest_function(m, "method", rank);
                }
            }
        }
    }

    /// `sort` and other functions that can stand after a list or an array.
    fn suggest_after_dot(&mut self, c: ClassId) {
        if let Some(ty) = self.wrapped(c) {
            // `c.isDigit()` calls a function of the class behind `char`.
            for m in self.members(c).methods.clone() {
                let is_open = self.template(m).is_static && self.template(m).ast.mods.vis != Visibility::Private;
                if is_open && self.signature(m).params.first() == Some(&ty) {
                    self.suggest_function(m, "method", 1);
                }
            }
        }
        let is_array = self.types.elem(self.class(c).ty).is_some();
        for name in super::call::AFTER_DOT.iter().map(|n| Sym::new(n)) {
            if !self.may_stand_after(c, name) || (name.as_str() != "sort" && !self.methods_named(c, name).is_empty()) {
                continue;
            }
            for m in self.global_functions(name) {
                let first = self.signature(m).params.first().copied();
                if first.is_some_and(|t| self.types.elem(t).is_some() == is_array) {
                    self.suggest_function(m, "method", 1);
                }
            }
        }
    }

    fn suggest_class(&mut self, name: Sym, id: ClassTemplateId, rank: u8) {
        let is_new = matches!(self.ask, Some(Ask { question: Question::Suggest { is_new: true, .. }, .. }));
        let t = &self.class_templates[id.0 as usize];
        let ast = t.ast.clone();
        let is_std = t.env.file == STD;
        if name.as_str().contains('$') || is_std && INTERNAL.split_whitespace().any(|n| n == name.as_str()) {
            return;
        }
        let mut constructors = ast.methods.iter().filter(|m| m.kind == FuncKind::Constructor).peekable();
        if is_new && constructors.peek().is_some() && constructors.all(|m| m.mods.vis == Visibility::Private) {
            return;
        }
        // `new Shape() { ... }` is more likely for a class of the program itself.
        if is_new && is_std && (ast.mods.is_abstract || matches!(ast.kind, ClassKind::Interface | ClassKind::Enum)) {
            return;
        }
        let kind = match ast.kind {
            ClassKind::Interface => "interface",
            ClassKind::Enum => "enum",
            ClassKind::Struct => "struct",
            ClassKind::Class | ClassKind::Record => "class",
        };
        let (detail, doc) = (self.class_text(&ast), self.doc(ast.name_span));
        let is_open = !ast.type_params.is_empty();
        let takes = is_new.then_some(true);
        let name = if is_new && is_open { format!("{name}<>") } else { name.to_string() };
        self.add_suggestion(Suggestion { name, kind, detail, doc, takes, rank });
    }

    /// `class Dog extends Animal`
    fn class_text(&self, ast: &ast::ClassDecl) -> String {
        let mut text = format!("{} {}", ast.kind.text(), ast.name);
        if !ast.type_params.is_empty() {
            let names: Vec<&str> = ast.type_params.iter().map(|p| p.name.as_str()).collect();
            text += &format!("<{}>", names.join(", "));
        }
        if ast.kind == ClassKind::Record {
            let part = |p: &ast::Param| p.ty.as_ref().map_or("", |t| self.sources.text_of(t.span.to(p.span)));
            text += &format!("({})", ast.components.iter().map(part).collect::<Vec<_>>().join(", "));
        }
        if let Some(parent) = &ast.parent {
            text += &format!(" extends {}", self.sources.text_of(parent.span));
        }
        if !ast.interfaces.is_empty() {
            let names: Vec<&str> = ast.interfaces.iter().map(|t| self.sources.text_of(t.span)).collect();
            let word = if ast.kind == ClassKind::Interface { "extends" } else { "implements" };
            text += &format!(" {word} {}", names.join(", "));
        }
        if self.has_short_names {
            let short = |word: &str| super::modern::short_exception(word).map_or(word.to_string(), String::from);
            text = text.split(' ').map(short).collect::<Vec<_>>().join(" ");
        }
        text
    }

    /// All types that can be used here.
    pub(crate) fn suggest_types(&mut self) {
        if !self.suggests() {
            return;
        }
        let is_new = matches!(self.ask, Some(Ask { question: Question::Suggest { is_new: true, .. }, .. }));
        if let Some(ask) = &mut self.ask {
            ask.is_answered = true;
        }
        // The nearest one with a name wins, so it comes last.
        let order: Vec<usize> = self.search_order().collect();
        for f in order.into_iter().rev() {
            let classes: Vec<(Sym, ClassTemplateId)> = self.files[f].classes.iter().map(|(n, c)| (*n, *c)).collect();
            for (name, id) in classes {
                // `IndexException` in place of what Java calls it.
                let name = match f == STD && self.has_short_names && self.is_library_exception(id) {
                    true => Sym::new(&self.class_templates[id.0 as usize].name),
                    false => name,
                };
                self.suggest_class(name, id, if f == STD { 5 } else { 3 });
            }
        }
        let mut level = self.env.class;
        while let Some(c) = level {
            self.suggest_nested(c);
            for p in self.class_template(c).ast.clone().type_params.iter().filter(|_| !is_new) {
                self.suggest_type_param(p.name);
            }
            level = self.class(c).outer;
        }
        let mut names = self.env.names.clone();
        while let Some(n) = names {
            match n.meaning {
                TypeName::Param(_) if is_new => {}
                TypeName::Param(_) => self.suggest_type_param(n.name),
                TypeName::Class(id, _) => self.suggest_class(n.name, id, 3),
            }
            names = n.next.clone();
        }
        if !is_new {
            self.add_words(TYPE_WORDS);
        }
    }

    fn suggest_type_param(&mut self, name: Sym) {
        let (detail, doc) = ("type parameter".to_string(), String::new());
        self.add_suggestion(Suggestion { name: name.to_string(), kind: "type", detail, doc, takes: None, rank: 3 });
    }

    fn suggest_nested(&mut self, c: ClassId) {
        for s in self.supertypes(c).iter().copied() {
            let nested: Vec<(Sym, ClassTemplateId)> = self.class_template(s).nested.iter().map(|(n, c)| (*n, *c)).collect();
            for (name, id) in nested {
                if self.may_use(s, self.class_templates[id.0 as usize].ast.mods.vis) {
                    self.suggest_class(name, id, 3);
                }
            }
        }
    }

    /// `path.MARK` where only a type can stand, or just `MARK`.
    pub(crate) fn suggest_type_in(&mut self, path: &[Sym]) {
        if !self.suggests() {
            return;
        }
        let Some((_, path)) = path.split_last().filter(|(_, path)| !path.is_empty()) else {
            self.suggest_types();
            self.add_words(DECLARING);
            return;
        };
        if let Some(TypeName::Class(id, _)) = self.find_type(path) {
            self.suggest_nested(self.class_templates[id.0 as usize].raw);
        }
    }

    /// Everything that a plain name can mean here.
    pub(crate) fn suggest_names(&mut self) {
        if !self.suggests() {
            return;
        }
        self.suggest_types();
        for holder in [self.special.math, self.special.globals] {
            let holder = self.class_templates[holder.expect("part of the standard library").0 as usize].raw;
            for m in self.members(holder).methods.clone() {
                let t = self.template(m);
                if t.is_static && t.ast.mods.vis != Visibility::Private {
                    self.suggest_function(m, "function", 4);
                }
            }
        }
        for (name, detail, doc) in BUILT_IN {
            let (name, detail, doc) = (name.to_string(), detail.to_string(), doc.to_string());
            self.add_suggestion(Suggestion { name, kind: "function", detail, doc, takes: Some(true), rank: 4 });
        }
        let order: Vec<usize> = self.search_order().filter(|f| *f != STD).collect();
        for f in order.into_iter().rev() {
            for ids in self.files[f].funcs.values().cloned().collect::<Vec<_>>() {
                for id in ids {
                    self.suggest_function(id, "function", 2);
                }
            }
            let globals: Vec<(Sym, GlobalId)> = self.files[f].globals.iter().map(|(n, g)| (*n, *g)).collect();
            for (name, id) in globals {
                self.suggest_global(name, id, 2);
            }
        }
        let has_object = !self.fns.is_empty() && self.find_local(Sym::new("this")).is_some();
        let mut levels = Vec::new();
        let mut level = self.env.class;
        while let Some(c) = level {
            levels.push(c);
            level = self.class(c).outer;
        }
        for c in levels.into_iter().rev() {
            self.suggest_members(c, has_object, true, 1);
        }
        self.suggest_locals();
        self.add_words(CODE_WORDS);
    }

    /// The code of a class inside a function can use the variables of the function.
    pub(crate) fn suggest_around(&mut self, class: &ast::ClassDecl) {
        if self.suggests() && class.names.iter().any(|n| is_mark(*n)) {
            self.suggest_locals();
            // What the class itself has comes later.
            self.ask.as_mut().unwrap().is_answered = false;
        }
    }

    fn suggest_locals(&mut self) {
        let first = self.fns.iter().rposition(|cx| !cx.is_lambda).unwrap_or(0);
        for depth in first..self.fns.len() {
            let cx = &self.fns[depth];
            let known: Vec<(Sym, Ty)> =
                cx.scopes.iter().flatten().map(|(n, id)| (*n, cx.locals[id.0 as usize].ty)).collect();
            for (name, ty) in known.into_iter().filter(|(n, _)| n.as_str() != "this") {
                self.suggest_variable(name.as_str(), "variable", ty, String::new(), 0);
            }
        }
    }

    /// `base.MARK`
    pub(crate) fn suggest_after(&mut self, base: &ast::Expr) {
        if !self.suggests() {
            return;
        }
        let text = self.sources.text_of(base.span).to_string();
        let base = self.base(base);
        match base {
            access::Base::Error => {}
            access::Base::Class(c) if self.wrapped(c).is_some_and(|ty| text == self.show(ty)) => {
                self.start_members(c);
                let ty = self.wrapped(c).unwrap();
                let names: &[&str] = match ty {
                    Ty::BOOL => &[],
                    Ty::DOUBLE | Ty::FLOAT => &["max", "min", "infinity", "nan"],
                    _ => &["max", "min"],
                };
                for name in names {
                    self.suggest_variable(name, "constant", ty, String::new(), 0);
                }
                for m in self.members(c).methods.clone() {
                    let is_open = self.template(m).is_static && self.template(m).ast.mods.vis != Visibility::Private;
                    if is_open && self.signature(m).params.first() != Some(&ty) {
                        self.suggest_function(m, "method", 1);
                    }
                }
            }
            access::Base::Class(c) => {
                self.start_members(c);
                self.suggest_members(c, false, true, 1);
                self.suggest_nested(c);
            }
            access::Base::Super(_, parent) => {
                self.start_members(parent);
                self.suggest_members(parent, true, false, 1);
            }
            access::Base::Program => self.suggest_names(),
            access::Base::Value(value) => {
                let value = self.through_pointer(value, Sym::new(MARK));
                let is_fixed = self.types.fixed(value.ty).is_some();
                if is_fixed || self.types.elem(value.ty).is_some() {
                    self.suggest_variable("length", "field", Ty::INT, "How many elements the array has.".into(), 0);
                }
                if is_fixed {
                    let (detail, doc) = ("clone()".into(), "An ordinary array with the same elements.".into());
                    self.add_suggestion(Suggestion { name: "clone".into(), kind: "method", detail, doc, takes: Some(false), rank: 1 });
                }
                let Some(c) = self.class_for(value.ty).filter(|_| !is_fixed) else { return };
                self.start_members(c);
                if self.types.elem(value.ty).is_some() {
                    self.suggest_variable("length", "field", Ty::INT, "How many elements the array has.".into(), 0);
                }
                self.suggest_members(c, true, false, 1);
                self.suggest_after_dot(c);
                if self.may_be_string(value.ty) {
                    self.suggest_members(ClassId::STRING, true, false, 1);
                }
            }
        }
    }

    /// Code can be checked several times, and only the last time all types are known.
    fn start_members(&mut self, c: ClassId) {
        if let Some(ask) = self.ask.as_mut().filter(|_| c != ClassId::OBJECT) {
            ask.suggestions.clear();
        }
    }

    /// `base::MARK`
    pub(crate) fn suggest_references(&mut self, r: &ast::MethodRef) -> bool {
        if !is_mark(r.name) {
            return false;
        }
        match (&r.base, &r.ty) {
            (Some(base), ty) if ty.is_none() || !self.is_type_name(base) => self.suggest_after(base),
            (_, Some(ty)) => {
                let ty = self.resolve_type(ty);
                if let Some(c) = self.class_for(ty) {
                    self.start_members(c);
                    self.suggest_members(c, true, true, 1);
                }
            }
            _ => {}
        }
        true
    }

    /// The constants of an enum after `case`.
    pub(crate) fn suggest_constants(&mut self, c: ClassId) {
        if self.suggests() {
            for k in &self.class_template(c).ast.clone().constants {
                let ty = self.class(c).ty;
                let doc = self.doc(k.span);
                self.suggest_variable(k.name.as_str(), "constant", ty, doc, 0);
            }
            self.add_words("null");
        }
    }

    /// `f(1, MARK)` can become `f(1, name = ...)`.
    pub(crate) fn suggest_arguments(&mut self, found: &[TemplateId], args: &[Arg]) {
        if !self.suggests() || !has_mark(args) {
            return;
        }
        let before = args.iter().position(|a| a.name.is_some()).unwrap_or(args.len()).min(args.len() - 1);
        for &id in found {
            let ast = self.template(id).ast.clone();
            for p in ast.params.iter().skip(before) {
                let Some(ty) = &p.ty else { continue };
                let mut detail = format!("{} {}", self.sources.text_of(ty.span), p.name);
                match &p.default {
                    Some(default) => detail += &format!(" = {}", self.sources.text_of(default.span)),
                    // Hardly anybody writes these names, unless they have begun to.
                    None if args.iter().all(|a| a.name.is_none()) => continue,
                    None => {}
                }
                self.suggest_argument(p.name, detail, String::new(), args, 0);
            }
        }
    }

    /// `new XGBoost(MARK)`: the fields that can be set there.
    pub(crate) fn suggest_field_args(&mut self, id: ClassTemplateId, args: &[Arg]) {
        if !self.suggests() || !has_mark(args) {
            return;
        }
        let c = self.usual_class(id);
        let mut names: Vec<Sym> = Vec::new();
        for m in self.constructors(c) {
            names.extend(self.template(m).ast.params.iter().map(|p| p.name));
        }
        for s in self.supertypes(c).iter().copied() {
            for f in self.members(s).fields.clone() {
                if f.is_final || f.vis != Visibility::Public || f.name.as_str().contains(' ') || names.contains(&f.name) {
                    continue;
                }
                let decl = self.class_template(s).ast.fields.iter().find(|d| d.name == f.name).cloned();
                let value = decl.as_ref().and_then(|d| d.init.as_ref()).map(|e| self.sources.text_of(e.span));
                let detail = match value.filter(|v| !v.contains('\n')) {
                    Some(value) => format!("{} {} = {value}", self.show(f.ty), f.name),
                    None => format!("{} {}", self.show(f.ty), f.name),
                };
                // What training finds out has no value yet. Functions are there to be set.
                let is_result = decl.is_some_and(|d| d.init.is_none()) && self.types.class_of(f.ty).is_none_or(|c| self.function_of(c).is_none());
                self.suggest_argument(f.name, detail, self.doc(f.span), args, if is_result { 1 } else { 0 });
            }
        }
    }

    fn suggest_argument(&mut self, name: Sym, detail: String, doc: String, args: &[Arg], rank: u8) {
        if !args.iter().any(|a| a.name.is_some_and(|(n, _)| n == name)) {
            self.add_suggestion(Suggestion { name: format!("{name} = "), kind: "argument", detail, doc, takes: None, rank });
        }
    }

    /// A class with the type arguments that it has if nobody says any.
    pub(crate) fn usual_class(&mut self, id: ClassTemplateId) -> ClassId {
        if self.class_templates[id.0 as usize].ast.type_params.is_empty() {
            return self.class_templates[id.0 as usize].raw;
        }
        let args = self.default_args(id, None);
        self.instantiate(id, None, args)
    }

    // ----- explanations -----

    /// Whether the question is what the name at `at` means, and nothing smaller is known.
    pub(crate) fn is_asked(&self, at: Span) -> bool {
        self.ask.as_ref().is_some_and(|a| {
            let is_better = a.explanation.as_ref().is_none_or(|e| at.hi - at.lo <= e.at.hi - e.at.lo);
            a.question == Question::Explain && a.covers(at) && is_better
        })
    }

    pub(crate) fn explain(&mut self, at: Span, text: String, declared: Option<Span>, doc: String) {
        if let Some(ask) = &mut self.ask {
            ask.is_answered = true;
            let declared = declared.filter(|s| *s != Span::default() && !self.sources.is_std(*s));
            ask.explanation = Some(Explanation { text, doc, at, declared });
        }
    }

    pub(crate) fn explain_text(&mut self, at: Span, text: &str) {
        if self.is_asked(at) {
            self.explain(at, text.into(), None, String::new());
        }
    }

    pub(crate) fn explain_built_in(&mut self, name: Sym, at: Span) {
        if let Some((_, text, doc)) = BUILT_IN.iter().find(|b| b.0 == name.as_str() && self.is_asked(at)) {
            self.explain(at, text.to_string(), None, doc.to_string());
        }
    }

    pub(crate) fn explain_name(&mut self, name: Sym, at: Span) {
        if !self.is_asked(at) && !self.finds_uses() || name.as_str().contains(' ') {
            return;
        }
        match self.find_name(name, at) {
            Some(names::Named::Local(id)) => self.explain_local(id, at),
            Some(names::Named::Alias(alias)) if self.finds_uses() => self.note_reference(at, alias.span),
            Some(names::Named::Alias(alias)) => {
                let place = alias.at(at);
                let before = self.ask.take();
                let ty = self.quietly(|c| c.expr_part(&place, None).ty);
                self.ask = before;
                let ty = ty.map_or("auto".into(), |ty| self.show(ty));
                self.explain(at, format!("{ty}& {name}"), Some(alias.span), String::new());
            }
            Some(names::Named::Field(_, owner, i)) => self.explain_field(owner, i, at),
            Some(names::Named::Global(id)) => self.explain_global(id, at),
            _ => {}
        }
    }

    pub(crate) fn explain_local(&mut self, id: LocalId, at: Span) {
        let declared = self.cx().info[id.0 as usize].span;
        self.note_use(at, declared);
        if self.is_asked(at) {
            let cx = self.cx();
            let (local, declared) = (&cx.locals[id.0 as usize], cx.info[id.0 as usize].span);
            let (name, ty) = (local.name, local.ty);
            if !name.as_str().contains(['$', ' ']) && !ty.is_error() {
                let text = format!("{} {name}", self.show(ty));
                self.explain(at, text, Some(declared), String::new());
            }
        }
    }

    pub(crate) fn explain_field(&mut self, owner: ClassId, index: u32, at: Span) {
        self.note_use(at, self.class(owner).fields[index as usize].span);
        if self.is_asked(at) {
            let f = self.class(owner).fields[index as usize].clone();
            let class = self.class_template(owner).name.clone();
            let text = format!("{} {class}.{}", self.show(f.ty), f.name);
            self.explain(at, text, Some(f.span), self.doc(f.span));
        }
    }

    pub(crate) fn explain_global(&mut self, id: GlobalId, at: Span) {
        self.note_use(at, self.globals[id.0 as usize].span);
        if self.is_asked(at) {
            let g = &self.globals[id.0 as usize];
            let (text, span) = (format!("{} {}", self.show(g.ty), g.name), g.span);
            self.explain(at, text, Some(span), self.doc(span));
        }
    }

    /// The function that a call means. `ret` is what it gives in this call.
    pub(crate) fn explain_function(&mut self, id: TemplateId, ret: Option<Ty>, at: Span) {
        self.note_use(at, self.template(id).ast.name_span);
        if self.is_asked(at) {
            let mut text = self.describe(id);
            let declared = self.signature(id).ret;
            if let Some(ret) = ret.filter(|r| !r.is_error() && self.types.is_open(declared)) {
                text += &format!("  // {}", self.show(ret));
            }
            let span = self.template(id).ast.name_span;
            self.explain(at, text, Some(span), self.function_doc(id));
        }
    }

    pub(crate) fn explain_class(&mut self, id: ClassTemplateId, at: Span) {
        if self.is_asked(at) {
            let ast = self.class_templates[id.0 as usize].ast.clone();
            let mut text = self.class_text(&ast);
            if matches!(ast.kind, ClassKind::Class | ClassKind::Struct) && !ast.mods.is_abstract {
                let c = self.usual_class(id);
                for m in self.constructors(c).into_iter().take(4) {
                    if self.template(m).ast.mods.vis != Visibility::Private {
                        text += &format!("\nnew {}", self.describe(m));
                    }
                }
            }
            self.explain(at, text, Some(ast.name_span), self.doc(ast.name_span));
        }
    }

    pub(crate) fn explain_type(&mut self, path: &[Sym], at: Span) {
        self.note_type(path, at);
        self.check_old_type(path, at);
        if self.is_asked(at) {
            if let Some(TypeName::Class(id, _)) = self.find_type(path) {
                self.explain_class(id, at);
            }
        }
    }

    /// The names where something is declared.
    fn explain_declarations(&mut self) {
        let Some(ask) = &self.ask else { return };
        let (file, offset) = (ask.file, ask.offset);
        let is_here = |s: Span| s.file == file && s.lo <= offset && offset <= s.hi;
        let is_function = |ast: &ast::FuncDecl| {
            is_here(ast.name_span) || ast.cases.iter().any(|(case, own)| *own == ast.name_span && is_here(*case))
        };
        let function = (0..self.templates.len()).rev().find(|i| is_function(&self.templates[*i].ast));
        let global = self.globals.iter().position(|g| is_here(g.span));
        let class = self.class_templates.iter().position(|t| is_here(t.ast.name_span) && t.base.is_none());
        let mut field = None;
        for (i, c) in self.classes.iter().enumerate() {
            field = field.or(c.fields.iter().position(|f| is_here(f.span)).map(|f| (ClassId(i as u32), f as u32)));
        }
        let forget = |c: &mut Self| c.ask.as_mut().unwrap().explanation = None;
        if let Some(id) = function {
            forget(self);
            let id = TemplateId(id as u32);
            let ast = self.template(id).ast.clone();
            let case = ast.cases.iter().map(|c| c.0).find(|s| is_here(*s));
            self.explain_function(id, None, case.unwrap_or(ast.name_span));
        }
        if let Some((c, i)) = field.filter(|(c, i)| !self.class(*c).fields[*i as usize].name.as_str().contains(' ')) {
            forget(self);
            self.explain_field(c, i, self.class(c).fields[i as usize].span);
        }
        if let Some(id) = global {
            forget(self);
            self.explain_global(GlobalId(id as u32), self.globals[id].span);
        }
        // The constructors that the compiler makes also have the name of the class as their place.
        let is_written = |id: usize| self.sources.text_of(self.templates[id].ast.name_span) == self.templates[id].ast.name.as_str();
        if let Some(id) = class.filter(|id| {
            let name = self.class_templates[*id].ast.name_span;
            function.is_none_or(|f| !is_written(f) || self.templates[f].ast.name_span == name)
        }) {
            forget(self);
            self.explain_class(ClassTemplateId(id as u32), self.class_templates[id].ast.name_span);
        }
    }

    // ----- calls -----

    /// Remembers what a call can mean, if it is the one that is being written.
    pub(crate) fn note_call(&mut self, found: &[TemplateId], call: Span) {
        let Some(ask) = &self.ask else { return };
        if ask.question != Question::Call || !ask.covers(call) || call.hi - call.lo > ask.width {
            return;
        }
        let mut signatures = Vec::new();
        for &id in found {
            let (text, params) = self.describe_parts(id);
            let ast = &self.template(id).ast;
            signatures.push(Signature {
                text,
                params,
                names: ast.params.iter().map(|p| p.name.to_string()).collect(),
                is_variadic: ast.params.last().is_some_and(|p| p.variadic),
                doc: self.function_doc(id),
            });
        }
        let ask = self.ask.as_mut().unwrap();
        ask.width = call.hi - call.lo;
        ask.signatures = signatures;
        ask.is_answered = true;
    }

    // ----- what is not checked yet -----

    /// Looks where the checker did not come.
    pub(crate) fn finish_question(&mut self) {
        let Some(ask) = &self.ask else { return };
        let (question, file) = (ask.question, ask.file);
        if question == Question::Explain {
            self.explain_declarations();
        }
        if question == Question::Uses {
            for (id, file) in self.sources.files.iter().enumerate() {
                if !file.is_std {
                    self.check_generic(id as u32);
                }
            }
            return self.finish_uses();
        }
        if !self.ask.as_ref().unwrap().is_answered {
            self.check_generic(file);
        }
        let ask = self.ask.as_ref().unwrap();
        if let (Question::Suggest { is_last: true, .. }, false) = (question, ask.is_answered) {
            self.env.file = self.files.len() - 1;
            self.suggest_types();
            // `catch (`, `extends` and the like inside a class, whose other classes are near.
            for i in 0..self.class_templates.len() {
                let t = &self.class_templates[i];
                if t.ast.name_span.file == file && t.env.class.is_some() && t.base.is_none() {
                    self.suggest_class(t.ast.name, ClassTemplateId(i as u32), 3);
                }
            }
            self.add_words(DECLARING);
        }
    }

    /// Generic code is checked for the types that it is used with. If it is not used yet, there
    /// are only the bounds.
    fn check_generic(&mut self, file: u32) {
        for i in 0..self.class_templates.len() {
            let ast = &self.class_templates[i].ast;
            if ast.name_span.file != file || ast.type_params.is_empty() {
                continue;
            }
            let c = self.usual_class(ClassTemplateId(i as u32));
            for m in self.members(c).methods.clone() {
                let args = self.signature(m).fallbacks.clone();
                self.instance(m, args);
            }
            self.field_init(c);
        }
        for i in 0..self.templates.len() {
            let t = &self.templates[i];
            if t.ast.name_span.file == file && t.insts.is_empty() && !t.ast.type_params.is_empty() {
                let args = self.signature(TemplateId(i as u32)).fallbacks.clone();
                self.instance(TemplateId(i as u32), args);
            }
        }
        self.drain_queue();
    }
}

fn has_mark(args: &[Arg]) -> bool {
    args.iter().any(|a| a.name.is_none() && matches!(strip_parens(&a.value).kind, Ast::Name(n) if is_mark(n)))
}

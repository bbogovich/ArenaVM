//! The level script language of Ritual's later games: C-like functions, threads and entity
//! commands. Source goes through a lexer and parser straight to bytecode for `vm.rs`.
//! Written from the scripts themselves. Names are case-insensitive, as the scripts assume.
use anyhow::{anyhow, bail, Result};
use macroquad::prelude::{vec3, Vec3};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Value {
    Float(f32),
    Str(String),
    Vector(Vec3),
    Entity(usize),
    /// An entity variable holding nothing.
    Null,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BinOp {
    Add, Sub, Mul, Div, Mod, Eq, Ne, Lt, Gt, Le, Ge, And, Or, BitAnd, BitOr, BitXor, Shl, Shr,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    Const(Value),
    Local(usize),
    SetLocal(usize),
    Global(usize),
    SetGlobal(usize),
    Pop,
    Dup,
    Bin(BinOp),
    Not,
    Neg,
    Jump(usize),
    JumpFalse(usize),
    /// Short-circuit: keep the left value and jump when it already decides the answer.
    JumpFalseKeep(usize),
    JumpTrueKeep(usize),
    Call(usize, usize),
    Thread(usize, usize),
    /// A command with no entity in front of it.
    Host(String, usize),
    /// An entity command: the entity sits on the stack below its arguments.
    Method(String, usize),
    /// `$name`, resolved when run, because scripts spawn and remove entities as they go.
    Named(String),
    /// `$( expression )`.
    NamedDynamic,
    Return(bool),
}

#[derive(Debug, Default)]
pub struct Function {
    pub name: String,
    pub params: usize,
    pub locals: Vec<Value>,
    pub code: Vec<Op>,
}

#[derive(Debug, Default)]
pub struct Program {
    pub functions: Vec<Function>,
    pub by_name: BTreeMap<String, usize>,
    pub globals: Vec<Value>,
    /// Runs once before `main`, setting global variables that have initial values.
    pub init: Option<usize>,
    /// Functions that failed to compile. They do nothing when called.
    pub errors: Vec<String>,
    /// Statements that could not be read and were left out; the rest of their function runs.
    pub skipped: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Number(f32),
    Str(String),
    Vector(Vec3),
    Ident(String),
    Named(String),
    /// `$(`: a target name computed at run time.
    DollarParen,
    Sym(&'static str),
    End,
}

const SYMBOLS: [&str; 37] = [
    "++", "--", "+=", "-=", "*=", "/=", "|=", "&=", "^=", "&&", "||", "==", "!=", "<=", ">=", "<<", ">>", "::", "->",
    "{", "}", "(", ")", ";", ",", ".", "=", "+", "-", "*", "/", "%", "<", ">", "!", "&", "|",
];

fn lex(source: &str) -> Result<Vec<(Token, usize)>> {
    let b = source.as_bytes();
    let mut i = 0;
    let mut line = 1;
    let mut out = Vec::new();
    while i < b.len() {
        let c = b[i] as char;
        if c == '\n' {
            line += 1;
            i += 1;
        } else if c.is_ascii_whitespace() {
            i += 1;
        } else if source[i..].starts_with("//") {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
        } else if source[i..].starts_with("/*") {
            let end = source[i + 2..].find("*/").map_or(b.len(), |e| i + 2 + e + 2);
            line += source[i..end].matches('\n').count();
            i = end;
        } else if c == '"' {
            i += 1;
            let mut text = String::new();
            while i < b.len() && b[i] != b'"' {
                if b[i] == b'\\' && i + 1 < b.len() {
                    i += 1;
                    match b[i] {
                        b'n' => text.push('\n'),
                        b't' => text.push('\t'),
                        other => text.push(other as char),
                    }
                } else {
                    if b[i] == b'\n' {
                        line += 1;
                    }
                    text.push(b[i] as char);
                }
                i += 1;
            }
            i += 1;
            out.push((Token::Str(text), line));
        } else if c == '\'' {
            let start = i + 1;
            let end = source[start..].find('\'').ok_or_else(|| anyhow!("line {line}: unterminated vector"))? + start;
            let v = source[start..end]
                .split_whitespace()
                .map(|t| t.parse::<f32>().unwrap_or(0.))
                .collect::<Vec<_>>();
            out.push((Token::Vector(vec3(
                v.first().copied().unwrap_or(0.),
                v.get(1).copied().unwrap_or(0.),
                v.get(2).copied().unwrap_or(0.),
            )), line));
            i = end + 1;
        } else if c == '$' {
            if b.get(i + 1) == Some(&b'(') {
                out.push((Token::DollarParen, line));
                i += 2;
            } else {
                let start = i + 1;
                i = start;
                while i < b.len() && ((b[i] as char).is_ascii_alphanumeric() || b[i] == b'_') {
                    i += 1;
                }
                out.push((Token::Named(source[start..i].to_ascii_lowercase()), line));
            }
        } else if c.is_ascii_digit() || (c == '.' && b.get(i + 1).is_some_and(|d| d.is_ascii_digit())) {
            let start = i;
            while i < b.len() && ((b[i] as char).is_ascii_digit() || b[i] == b'.') {
                i += 1;
            }
            // `6choosespawner` and the like: an identifier that begins with a digit.
            if i < b.len() && ((b[i] as char).is_ascii_alphabetic() || b[i] == b'_') {
                while i < b.len() && ((b[i] as char).is_ascii_alphanumeric() || b[i] == b'_') {
                    i += 1;
                }
                out.push((Token::Ident(source[start..i].to_ascii_lowercase()), line));
            } else {
                let number = source[start..i].parse::<f32>().map_err(|e| anyhow!("line {line}: {e}"))?;
                out.push((Token::Number(number), line));
            }
        } else if c.is_ascii_alphabetic() || c == '_' {
            let start = i;
            while i < b.len() && ((b[i] as char).is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            out.push((Token::Ident(source[start..i].to_ascii_lowercase()), line));
        } else if let Some(symbol) = SYMBOLS.iter().find(|s| source[i..].starts_with(**s)) {
            out.push((Token::Sym(symbol), line));
            i += symbol.len();
        } else if c == '^' {
            out.push((Token::Sym("^"), line));
            i += 1;
        } else {
            bail!("line {line}: unexpected character {c:?}");
        }
    }
    out.push((Token::End, line));
    Ok(out)
}

fn default_for(kind: &str) -> Option<Value> {
    Some(match kind {
        "float" | "int" => Value::Float(0.),
        "string" => Value::Str(String::new()),
        "vector" => Value::Vector(Vec3::ZERO),
        "entity" => Value::Null,
        _ => return None,
    })
}

struct Scope {
    names: Vec<BTreeMap<String, usize>>,
    locals: Vec<Value>,
}
impl Scope {
    fn find(&self, name: &str) -> Option<usize> {
        self.names.iter().rev().find_map(|s| s.get(name).copied())
    }
    fn declare(&mut self, name: String, value: Value) -> usize {
        self.locals.push(value);
        let slot = self.locals.len() - 1;
        self.names.last_mut().unwrap().insert(name, slot);
        slot
    }
}

struct Parser {
    tokens: Vec<(Token, usize)>,
    at: usize,
    program: Program,
    global_names: BTreeMap<String, usize>,
    /// Bodies to compile once every function's name is known, so order never matters.
    bodies: Vec<(usize, usize, Vec<(String, Value)>)>,
    init_code: Vec<Op>,
    code: Vec<Op>,
    scope: Scope,
    breaks: Vec<Vec<usize>>,
    continues: Vec<Vec<usize>>,
    /// Statements left out of the function being compiled (see `block`).
    skipped: Vec<String>,
}

impl Parser {
    fn peek(&self) -> &Token {
        &self.tokens[self.at].0
    }
    fn line(&self) -> usize {
        self.tokens[self.at].1
    }
    fn next(&mut self) -> Token {
        let token = self.tokens[self.at].0.clone();
        if self.at + 1 < self.tokens.len() {
            self.at += 1;
        }
        token
    }
    fn is(&self, symbol: &str) -> bool {
        matches!(self.peek(), Token::Sym(s) if *s == symbol)
    }
    fn is_word(&self, word: &str) -> bool {
        matches!(self.peek(), Token::Ident(s) if s == word)
    }
    fn accept(&mut self, symbol: &str) -> bool {
        let found = self.is(symbol);
        if found {
            self.next();
        }
        found
    }
    fn expect(&mut self, symbol: &str) -> Result<()> {
        if self.accept(symbol) {
            return Ok(());
        }
        bail!("line {}: expected `{symbol}`, found {:?}", self.line(), self.peek())
    }
    fn ident(&mut self) -> Result<String> {
        match self.next() {
            Token::Ident(name) => Ok(name),
            other => bail!("line {}: expected a name, found {other:?}", self.line()),
        }
    }

    /// First pass: every function and global, skipping bodies.
    fn declarations(&mut self) -> Result<()> {
        while *self.peek() != Token::End {
            if self.accept(";") {
                continue;
            }
            let kind = self.ident()?;
            let is_void = kind == "void";
            if !is_void && default_for(&kind).is_none() {
                bail!("line {}: expected a declaration, found {kind}", self.line());
            }
            let name = self.ident()?;
            if self.accept("(") {
                let mut params = Vec::new();
                while !self.accept(")") {
                    let kind = self.ident()?;
                    let name = self.ident()?;
                    params.push((name, default_for(&kind).unwrap_or(Value::Null)));
                    self.accept(",");
                }
                if self.accept(";") {
                    self.function_slot(&name);
                    continue;
                }
                let slot = self.function_slot(&name);
                self.program.functions[slot].params = params.len();
                self.bodies.push((slot, self.at, params));
                self.skip_block()?;
            } else {
                self.global_rest(name, &kind)?;
            }
        }
        Ok(())
    }
    fn function_slot(&mut self, name: &str) -> usize {
        if let Some(&slot) = self.program.by_name.get(name) {
            return slot;
        }
        self.program.functions.push(Function { name: name.to_owned(), ..Default::default() });
        let slot = self.program.functions.len() - 1;
        self.program.by_name.insert(name.to_owned(), slot);
        slot
    }
    fn skip_block(&mut self) -> Result<()> {
        self.expect("{")?;
        let mut depth = 1;
        while depth > 0 {
            match self.next() {
                Token::Sym("{") => depth += 1,
                Token::Sym("}") => depth -= 1,
                Token::End => bail!("unclosed block"),
                _ => {}
            }
        }
        Ok(())
    }
    fn global_rest(&mut self, first: String, kind: &str) -> Result<()> {
        let mut name = first;
        loop {
            let slot = *self.global_names.entry(name.clone()).or_insert_with(|| {
                self.program.globals.push(default_for(kind).unwrap_or(Value::Null));
                self.program.globals.len() - 1
            });
            if self.accept("=") {
                // Initial values are compiled later into the init routine, using literals only.
                let start = self.at;
                while !self.is(",") && !self.is(";") && *self.peek() != Token::End {
                    self.next();
                }
                self.init_code.push(Op::Const(Value::Float(start as f32)));
                self.init_code.push(Op::SetGlobal(slot));
            }
            if !self.accept(",") {
                break;
            }
            name = self.ident()?;
        }
        self.accept(";");
        Ok(())
    }

    fn compile_bodies(&mut self) -> Result<()> {
        // Global initial values: re-read each one's tokens now that everything is known.
        let pending = std::mem::take(&mut self.init_code);
        let mut init = Vec::new();
        for pair in pending.chunks_exact(2) {
            let (Op::Const(Value::Float(start)), Op::SetGlobal(slot)) = (&pair[0], &pair[1]) else { continue };
            self.at = *start as usize;
            self.code = Vec::new();
            self.scope = Scope { names: vec![BTreeMap::new()], locals: Vec::new() };
            self.expression()?;
            init.append(&mut self.code);
            init.push(Op::SetGlobal(*slot));
            init.push(Op::Pop);
        }
        if !init.is_empty() {
            init.push(Op::Return(false));
            let slot = self.function_slot("<init>");
            self.program.functions[slot].code = init;
            self.program.init = Some(slot);
        }
        for (slot, start, params) in std::mem::take(&mut self.bodies) {
            self.at = start;
            self.code = Vec::new();
            self.scope = Scope { names: vec![BTreeMap::new()], locals: Vec::new() };
            for (name, value) in params {
                self.scope.declare(name, value);
            }
            let name = self.program.functions[slot].name.clone();
            // One function the parser cannot read must not lose the whole level.
            if let Err(error) = self.block() {
                self.program.errors.push(format!("in {name}: {error}"));
                self.code = vec![Op::Return(false)];
                self.scope.names.truncate(1);
            }
            for skipped in std::mem::take(&mut self.skipped) {
                self.program.skipped.push(format!("in {name}: {skipped}"));
            }
            self.code.push(Op::Return(false));
            self.program.functions[slot].code = std::mem::take(&mut self.code);
            self.program.functions[slot].locals = std::mem::take(&mut self.scope.locals);
        }
        Ok(())
    }

    fn block(&mut self) -> Result<()> {
        self.expect("{")?;
        self.scope.names.push(BTreeMap::new());
        while !self.accept("}") {
            if *self.peek() == Token::End {
                bail!("unclosed block");
            }
            self.recovering_statement()?;
        }
        self.scope.names.pop();
        Ok(())
    }
    /// A statement that can't be read is left out, from where it starts to its `;`, and the
    /// function goes on: m7l1b's team-sighting threads each have `$klingon.ai_off);`, and the
    /// level plays in the original game, so its compiler gets past such a slip (assumed: how
    /// it recovers isn't known; skipping the statement is the least it could do). A block left
    /// open still fails the function.
    fn recovering_statement(&mut self) -> Result<()> {
        let start = self.at;
        let code = self.code.len();
        let depth = self.scope.names.len();
        let loops = (self.breaks.len(), self.continues.len());
        let inner = (self.breaks.last().map_or(0, Vec::len), self.continues.last().map_or(0, Vec::len));
        let Err(error) = self.statement() else { return Ok(()) };
        if *self.peek() == Token::End {
            return Err(error);
        }
        self.code.truncate(code);
        self.scope.names.truncate(depth);
        self.breaks.truncate(loops.0);
        self.continues.truncate(loops.1);
        if let Some(list) = self.breaks.last_mut() {
            list.truncate(inner.0);
        }
        if let Some(list) = self.continues.last_mut() {
            list.truncate(inner.1);
        }
        // On to the end of the statement, staying inside the block it was in.
        self.at = self.at.max(start + 1).min(self.tokens.len() - 1);
        let mut nested = 0usize;
        loop {
            match self.peek() {
                Token::End => break,
                Token::Sym(";") if nested == 0 => {
                    self.next();
                    break;
                }
                Token::Sym("}") if nested == 0 => break,
                Token::Sym("{") => nested += 1,
                Token::Sym("}") => nested -= 1,
                _ => {}
            }
            self.next();
        }
        self.skipped.push(format!("left out a statement it couldn't read ({error})"));
        Ok(())
    }
    fn statement(&mut self) -> Result<()> {
        if self.is("{") {
            return self.block();
        }
        if self.accept(";") {
            return Ok(());
        }
        if let Token::Ident(word) = self.peek().clone() {
            match word.as_str() {
                "if" => return self.if_statement(),
                "while" => return self.while_statement(),
                "do" if matches!(self.tokens[self.at + 1].0, Token::Sym("{")) => return self.do_statement(),
                "for" => return self.for_statement(),
                "return" => {
                    self.next();
                    let value = !self.is(";") && !self.is("}");
                    if value {
                        self.expression()?;
                    }
                    self.accept(";");
                    self.code.push(Op::Return(value));
                    return Ok(());
                }
                "break" | "continue" => {
                    self.next();
                    self.accept(";");
                    let at = self.code.len();
                    self.code.push(Op::Jump(usize::MAX));
                    let list = if word == "break" { &mut self.breaks } else { &mut self.continues };
                    list.last_mut().ok_or_else(|| anyhow!("{word} outside a loop"))?.push(at);
                    return Ok(());
                }
                kind if default_for(kind).is_some() => {
                    // `float x` declares; `float(...)`, if any script wrote it, would not.
                    let next = &self.tokens[self.at + 1].0;
                    if matches!(next, Token::Ident(_)) {
                        return self.local_declaration();
                    }
                }
                _ => {}
            }
        }
        self.expression()?;
        self.code.push(Op::Pop);
        self.accept(";");
        Ok(())
    }
    fn local_declaration(&mut self) -> Result<()> {
        let kind = self.ident()?;
        let default = default_for(&kind).unwrap();
        loop {
            let name = self.ident()?;
            // A name the function already has is the same variable, keeping its value: the
            // tricorder's routing puzzle declares one of its parameters again (assumed for blocks:
            // the original's language has one set of names to a function).
            let known = self.scope.find(&name);
            let slot = known.unwrap_or_else(|| self.scope.declare(name, default.clone()));
            // A local keeps its initial value on every entry to the block, as a loop expects.
            if self.accept("=") {
                self.assignment()?;
                self.code.push(Op::SetLocal(slot));
                self.code.push(Op::Pop);
            } else if known.is_none() {
                self.code.push(Op::Const(default.clone()));
                self.code.push(Op::SetLocal(slot));
                self.code.push(Op::Pop);
            }
            if !self.accept(",") {
                break;
            }
        }
        self.accept(";");
        Ok(())
    }
    fn if_statement(&mut self) -> Result<()> {
        self.next();
        self.expect("(")?;
        self.expression()?;
        self.expect(")")?;
        let skip = self.code.len();
        self.code.push(Op::JumpFalse(usize::MAX));
        self.statement()?;
        if self.is_word("else") {
            self.next();
            let over = self.code.len();
            self.code.push(Op::Jump(usize::MAX));
            self.code[skip] = Op::JumpFalse(self.code.len());
            self.statement()?;
            self.code[over] = Op::Jump(self.code.len());
        } else {
            self.code[skip] = Op::JumpFalse(self.code.len());
        }
        Ok(())
    }
    fn finish_loop(&mut self, continue_to: usize) {
        let end = self.code.len();
        for at in self.breaks.pop().unwrap_or_default() {
            self.code[at] = Op::Jump(end);
        }
        for at in self.continues.pop().unwrap_or_default() {
            self.code[at] = Op::Jump(continue_to);
        }
    }
    fn while_statement(&mut self) -> Result<()> {
        self.next();
        let top = self.code.len();
        self.expect("(")?;
        self.expression()?;
        self.expect(")")?;
        let exit = self.code.len();
        self.code.push(Op::JumpFalse(usize::MAX));
        self.breaks.push(Vec::new());
        self.continues.push(Vec::new());
        self.statement()?;
        self.code.push(Op::Jump(top));
        self.code[exit] = Op::JumpFalse(self.code.len());
        self.finish_loop(top);
        Ok(())
    }
    /// `do statement while ( condition );`: the body runs once before the first test.
    fn do_statement(&mut self) -> Result<()> {
        self.next();
        let top = self.code.len();
        self.breaks.push(Vec::new());
        self.continues.push(Vec::new());
        self.statement()?;
        let test = self.code.len();
        if !self.is_word("while") {
            bail!("line {}: do without while", self.line());
        }
        self.next();
        self.expect("(")?;
        self.expression()?;
        self.expect(")")?;
        self.accept(";");
        // Loop back while true: jump out when false, else back to the top.
        self.code.push(Op::JumpFalse(self.code.len() + 2));
        self.code.push(Op::Jump(top));
        self.finish_loop(test);
        Ok(())
    }
    fn for_statement(&mut self) -> Result<()> {
        self.next();
        self.expect("(")?;
        self.scope.names.push(BTreeMap::new());
        if !self.accept(";") {
            self.statement()?;
        }
        let top = self.code.len();
        let mut exit = None;
        if !self.is(";") {
            self.expression()?;
            exit = Some(self.code.len());
            self.code.push(Op::JumpFalse(usize::MAX));
        }
        self.expect(";")?;
        // The step is written first but runs last, so it is compiled aside and appended.
        let mut step = Vec::new();
        if !self.is(")") {
            let saved = std::mem::take(&mut self.code);
            self.expression()?;
            self.code.push(Op::Pop);
            step = std::mem::replace(&mut self.code, saved);
        }
        self.expect(")")?;
        self.breaks.push(Vec::new());
        self.continues.push(Vec::new());
        self.statement()?;
        let continue_to = self.code.len();
        self.code.extend(step);
        self.code.push(Op::Jump(top));
        if let Some(exit) = exit {
            self.code[exit] = Op::JumpFalse(self.code.len());
        }
        self.finish_loop(continue_to);
        self.scope.names.pop();
        Ok(())
    }

    fn expression(&mut self) -> Result<()> {
        self.assignment()
    }
    /// Store the value on top of the stack, keeping it there as the expression's own value.
    fn store(&mut self, name: &str) -> Result<()> {
        if let Some(slot) = self.scope.find(name) {
            self.code.push(Op::SetLocal(slot));
        } else if let Some(&slot) = self.global_names.get(name) {
            self.code.push(Op::SetGlobal(slot));
        } else if let Some((base, axis @ ("x" | "y" | "z"))) = name.rsplit_once('_').filter(|(base, _)| !base.is_empty() && self.known(base)) {
            // `vec_x = …` changes that component of the vector: `vec = vectorsetx(vec, …)`.
            let part = self.scope.declare(" part".to_owned(), Value::Float(0.));
            self.code.push(Op::SetLocal(part));
            self.code.push(Op::Pop);
            self.load(base);
            self.code.push(Op::Local(part));
            self.code.push(Op::Host(format!("vectorset{axis}"), 2));
            self.store(base)?;
            self.code.push(Op::Pop);
            self.code.push(Op::Local(part));
        } else {
            // Scripts occasionally assign a name they never declared. It acts as a local.
            let slot = self.scope.declare(name.to_owned(), Value::Float(0.));
            self.code.push(Op::SetLocal(slot));
        }
        Ok(())
    }
    fn known(&self, name: &str) -> bool {
        self.scope.find(name).is_some() || self.global_names.contains_key(name)
    }
    fn load(&mut self, name: &str) -> bool {
        if let Some(slot) = self.scope.find(name) {
            self.code.push(Op::Local(slot));
            true
        } else if let Some(&slot) = self.global_names.get(name) {
            self.code.push(Op::Global(slot));
            true
        } else if let Some((base, axis @ ("x" | "y" | "z"))) = name.rsplit_once('_') {
            // `vec_x`: a component of a vector variable, read as `vectorgetx(vec)`.
            if !base.is_empty() && self.load(base) {
                self.code.push(Op::Host(format!("vectorget{axis}"), 1));
                true
            } else {
                false
            }
        } else {
            false
        }
    }
    fn assignment(&mut self) -> Result<()> {
        // Only a plain name is assignable, so look ahead rather than parse and undo.
        if let (Token::Ident(name), Token::Sym(op)) =
            (self.peek().clone(), self.tokens[self.at + 1].0.clone())
        {
            let compound = match op {
                "+=" => Some(BinOp::Add),
                "-=" => Some(BinOp::Sub),
                "*=" => Some(BinOp::Mul),
                "/=" => Some(BinOp::Div),
                "|=" => Some(BinOp::BitOr),
                "&=" => Some(BinOp::BitAnd),
                "^=" => Some(BinOp::BitXor),
                _ => None,
            };
            if op == "=" || compound.is_some() {
                self.next();
                self.next();
                if let Some(operator) = compound {
                    if !self.load(&name) {
                        self.code.push(Op::Const(Value::Float(0.)));
                    }
                    self.assignment()?;
                    self.code.push(Op::Bin(operator));
                } else {
                    self.assignment()?;
                }
                return self.store(&name);
            }
        }
        self.binary(0)
    }
    fn binary(&mut self, level: usize) -> Result<()> {
        const LEVELS: [&[(&str, BinOp)]; 8] = [
            &[("||", BinOp::Or)],
            &[("&&", BinOp::And)],
            &[("|", BinOp::BitOr), ("^", BinOp::BitXor)],
            &[("&", BinOp::BitAnd)],
            &[("==", BinOp::Eq), ("!=", BinOp::Ne)],
            &[("<=", BinOp::Le), (">=", BinOp::Ge), ("<", BinOp::Lt), (">", BinOp::Gt), ("<<", BinOp::Shl), (">>", BinOp::Shr)],
            &[("+", BinOp::Add), ("-", BinOp::Sub)],
            &[("*", BinOp::Mul), ("/", BinOp::Div), ("%", BinOp::Mod)],
        ];
        if level == LEVELS.len() {
            return self.unary();
        }
        self.binary(level + 1)?;
        loop {
            let Some(&(symbol, op)) = LEVELS[level].iter().find(|(s, _)| self.is(s)) else {
                return Ok(());
            };
            self.expect(symbol)?;
            let jump = match op {
                BinOp::Or => Some(Op::JumpTrueKeep(usize::MAX)),
                BinOp::And => Some(Op::JumpFalseKeep(usize::MAX)),
                _ => None,
            };
            if let Some(jump) = jump {
                let at = self.code.len();
                self.code.push(jump);
                self.binary(level + 1)?;
                self.code.push(Op::Bin(op));
                let end = self.code.len();
                self.code[at] = match op {
                    BinOp::Or => Op::JumpTrueKeep(end),
                    _ => Op::JumpFalseKeep(end),
                };
            } else {
                self.binary(level + 1)?;
                self.code.push(Op::Bin(op));
            }
        }
    }
    fn unary(&mut self) -> Result<()> {
        if self.accept("!") {
            self.unary()?;
            self.code.push(Op::Not);
            return Ok(());
        }
        if self.accept("-") {
            self.unary()?;
            self.code.push(Op::Neg);
            return Ok(());
        }
        if self.accept("+") {
            return self.unary();
        }
        if self.is("++") || self.is("--") {
            let plus = self.is("++");
            self.next();
            let name = self.ident()?;
            self.load(&name);
            self.code.push(Op::Const(Value::Float(1.)));
            self.code.push(Op::Bin(if plus { BinOp::Add } else { BinOp::Sub }));
            return self.store(&name);
        }
        self.postfix()
    }
    fn arguments(&mut self) -> Result<usize> {
        let mut count = 0;
        while !self.accept(")") {
            if *self.peek() == Token::End {
                bail!("line {}: unclosed call", self.line());
            }
            self.assignment()?;
            count += 1;
            self.accept(",");
        }
        Ok(count)
    }
    fn postfix(&mut self) -> Result<()> {
        // `name++` needs the name itself, so it is spotted before the primary consumes it.
        if let (Token::Ident(name), Token::Sym(op)) =
            (self.peek().clone(), self.tokens[self.at + 1].0.clone())
        {
            if op == "++" || op == "--" {
                self.next();
                self.next();
                // The old value is the expression's value; the new one is stored.
                self.load(&name);
                self.code.push(Op::Dup);
                self.code.push(Op::Const(Value::Float(1.)));
                self.code.push(Op::Bin(if op == "++" { BinOp::Add } else { BinOp::Sub }));
                self.store(&name)?;
                self.code.push(Op::Pop);
                return Ok(());
            }
        }
        self.primary()?;
        while self.accept(".") {
            let method = self.ident()?;
            let count = if self.accept("(") {
                self.arguments()?
            } else {
                // Some scripts write a command with no parentheses before `;`.
                let mut count = 0;
                while !self.is(";") && !self.is(")") && !self.is(",") && !self.is("}") && *self.peek() != Token::End {
                    self.binary(6)?;
                    count += 1;
                }
                count
            };
            self.code.push(Op::Method(method, count));
        }
        Ok(())
    }
    fn primary(&mut self) -> Result<()> {
        let line = self.line();
        match self.next() {
            Token::Number(n) => self.code.push(Op::Const(Value::Float(n))),
            Token::Str(s) => self.code.push(Op::Const(Value::Str(s))),
            Token::Vector(v) => self.code.push(Op::Const(Value::Vector(v))),
            Token::Named(name) => self.code.push(Op::Named(name)),
            Token::DollarParen => {
                self.expression()?;
                self.expect(")")?;
                self.code.push(Op::NamedDynamic);
            }
            Token::Sym("(") => {
                self.expression()?;
                self.expect(")")?;
            }
            Token::Ident(word) if word == "thread" => {
                let name = self.ident()?;
                let count = if self.accept("(") { self.arguments()? } else { 0 };
                let slot = self.function_slot(&name);
                self.code.push(Op::Thread(slot, count));
            }
            Token::Ident(name) => {
                if self.accept("(") {
                    let count = self.arguments()?;
                    match self.program.by_name.get(&name) {
                        Some(&slot) => self.code.push(Op::Call(slot, count)),
                        None => self.code.push(Op::Host(name, count)),
                    }
                } else if !self.load(&name) {
                    // A bare unknown name in front of a dot is a built-in object (`cam.load`).
                    self.code.push(Op::Named(name));
                }
            }
            other => bail!("line {line}: unexpected {other:?}"),
        }
        Ok(())
    }
}

/// Compile one script. `read` supplies the text of includes; each is taken once, as the shared
/// script files include each other freely.
pub fn compile(path: &str, read: &mut dyn FnMut(&str) -> Option<String>) -> Result<Program> {
    fn gather(
        path: &str,
        read: &mut dyn FnMut(&str) -> Option<String>,
        seen: &mut Vec<String>,
        out: &mut String,
    ) -> Result<()> {
        let key = path.replace('\\', "/").to_ascii_lowercase();
        if seen.contains(&key) {
            return Ok(());
        }
        seen.push(key.clone());
        let text = read(&key).ok_or_else(|| anyhow!("missing script {path}"))?;
        for line in text.lines() {
            let trimmed = line.trim_start();
            if let Some(rest) = trimmed.strip_prefix("#include") {
                let file = rest.trim().trim_matches('"');
                // A missing shared file surfaces later as unknown commands, not a dead level.
                let _ = gather(file, read, seen, out);
                out.push('\n');
            } else if trimmed.starts_with('#') {
                out.push('\n');
            } else {
                out.push_str(line);
                out.push('\n');
            }
        }
        Ok(())
    }
    let mut source = String::new();
    gather(path, read, &mut Vec::new(), &mut source)?;
    let tokens = lex(&source).map_err(|e| anyhow!("{path}: {e}"))?;
    let mut parser = Parser {
        tokens,
        at: 0,
        program: Program::default(),
        global_names: BTreeMap::new(),
        bodies: Vec::new(),
        init_code: Vec::new(),
        code: Vec::new(),
        scope: Scope { names: vec![BTreeMap::new()], locals: Vec::new() },
        breaks: Vec::new(),
        continues: Vec::new(),
        skipped: Vec::new(),
    };
    parser.declarations().map_err(|e| anyhow!("{path}: {e}"))?;
    parser.compile_bodies().map_err(|e| anyhow!("{path}: {e}"))?;
    Ok(parser.program)
}

impl Value {
    /// The same value, with no float the save format can't write. Scripts wait "forever" with
    /// an infinite time, so very large stands in for that.
    pub fn finite(&self) -> Self {
        let fix = |f: f32| if f.is_finite() { f } else { 1e30 };
        match self {
            Self::Float(f) => Self::Float(fix(*f)),
            Self::Vector(v) => Self::Vector(macroquad::prelude::vec3(fix(v.x), fix(v.y), fix(v.z))),
            other => other.clone(),
        }
    }
}

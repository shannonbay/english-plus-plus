//! Reads declarations (first pass) and sentences (second pass).

use crate::fail_at;
use crate::lexer::{lex, Kind, Token};

/// One piece of a sentence. `kind` says what it is; the other fields depend on it.
#[derive(Clone, Debug, Default)]
pub struct Node {
    pub kind: &'static str,
    pub text: Vec<u8>,
    pub preps: Vec<String>,
    pub token: usize,
    pub kids: Vec<Node>,
}

impl Node {
    pub fn name(&self) -> String {
        String::from_utf8_lossy(&self.text).into_owned()
    }
}

#[derive(Clone, Debug)]
pub struct Param {
    pub name: String,
    pub typ: String,
    pub token: usize,
}

/// A verb acts, a noun answers with a value, an adjective answers with a Truth.
#[derive(Clone, Debug)]
pub struct Function {
    pub kind: &'static str,
    pub name: String,
    pub preps: Vec<String>,
    pub params: Vec<Param>,
    pub result: String,
    pub token: usize,
    pub body: usize,
}

#[derive(Clone, Debug)]
pub struct Thing {
    pub name: String,
    pub fields: Vec<Param>,
}

#[derive(Clone, Debug)]
pub struct Global {
    pub name: String,
    pub token: usize,
}

pub const PREPOSITIONS: &[&str] =
    &["to", "from", "in", "into", "with", "at", "by", "on", "onto", "for", "as", "under", "over", "than"];

const RESERVED: &[&str] = &[
    "an", "the", "is", "becomes", "and", "or", "not", "if", "otherwise", "while", "for", "of", "new", "true", "false",
    "program", "answer", "work", "loop", "that",
];

/// These words may name a value, because their place in a sentence shows which is meant.
const OPERATORS: &[&str] = &["a", "plus", "minus", "times", "divided", "modulo", "followed"];

pub struct Parser {
    pub tokens: Vec<Token>,
    pub pos: usize,
    pub functions: Vec<Function>,
    pub things: Vec<Thing>,
    pub globals: Vec<Global>,
    /// The ways each noun, verb and adjective may be used, such as "noun item at ".
    /// A star stands for the object of an adjective: "adjective matching * at ".
    pub signatures: Vec<String>,
    pub files: Vec<String>,
    /// How many globals and signatures belong to the runtime. While its own
    /// sentences are read, it must not see the words that a program defines.
    pub runtime_globals: usize,
    pub runtime_signatures: usize,
    pub inside_runtime: bool,
    /// Type names that were mentioned, to be checked after the first pass.
    pub mentions: Vec<(String, usize)>,
}

fn capital(word: &[u8]) -> bool {
    word.first().map_or(false, |c| c.is_ascii_uppercase())
}

impl Parser {
    pub fn new() -> Self {
        Parser {
            tokens: vec![],
            pos: 0,
            functions: vec![],
            things: vec![],
            globals: vec![],
            signatures: [
                "noun item at ", "noun byte at ", "noun length ", "noun embedding ", "noun raw-word ",
                "noun raw-byte ", "noun raw-address ", "noun raw-text ", "adjective empty ",
                "noun raw-frame ", "noun raw-globals ", "noun raw-global-count ",
                "noun value in ", "noun keys ", "adjective containing * ",
            ]
            .map(String::from)
            .to_vec(),
            files: vec![],
            runtime_globals: 0,
            runtime_signatures: 0,
            inside_runtime: false,
            mentions: vec![],
        }
    }

    // ---- Small helpers ----

    pub fn error(&self, token: usize, message: &str, hint: &str) -> ! {
        let t = &self.tokens[token];
        fail_at(&t.file, t.line, message, hint)
    }
    fn peek(&self) -> &Token {
        &self.tokens[self.pos]
    }
    fn ahead(&self, n: usize) -> &Token {
        &self.tokens[(self.pos + n).min(self.tokens.len() - 1)]
    }
    fn accept(&mut self, word: &str) -> bool {
        let yes = self.peek().is(word);
        if yes {
            self.pos += 1;
        }
        yes
    }
    fn accept_mark(&mut self, mark: &str) -> bool {
        let yes = self.peek().is_mark(mark);
        if yes {
            self.pos += 1;
        }
        yes
    }
    fn expect(&mut self, word: &str, hint: &str) {
        if !self.accept(word) {
            self.error(self.pos, &format!("expected '{}' but found {}", word, self.peek().show()), hint);
        }
    }
    fn expect_mark(&mut self, mark: &str, hint: &str) {
        if !self.accept_mark(mark) {
            self.error(self.pos, &format!("expected '{}' but found {}", mark, self.peek().show()), hint);
        }
    }
    fn period(&mut self) {
        self.expect_mark(".", "every sentence ends with a period; put parentheses around a nested expression");
    }
    fn accept_article(&mut self) -> bool {
        self.accept("a") || self.accept("an")
    }
    fn preposition(&self) -> bool {
        self.peek().kind == Kind::Word && PREPOSITIONS.contains(&self.peek().string().as_str())
    }

    /// A name that a program may define: lower case and not reserved.
    fn name(&mut self, what: &str) -> String {
        let t = self.peek().clone();
        let s = t.string();
        if t.kind != Kind::Word {
            self.error(self.pos, &format!("expected the name of {} but found {}", what, t.show()), "names are words such as total or word-count");
        }
        if capital(&t.text) {
            self.error(self.pos, &format!("'{}' cannot name {}", s, what), "only types begin with a capital letter");
        }
        if RESERVED.contains(&s.as_str()) || PREPOSITIONS.contains(&s.as_str()) {
            self.error(self.pos, &format!("'{}' cannot name {}", s, what), "this word is part of the grammar, so choose another");
        }
        self.pos += 1;
        s
    }

    /// Can this word continue a name of several words, such as "roman numeral"?
    fn continues_name(&self, ahead: usize) -> bool {
        let t = self.ahead(ahead);
        let s = t.string();
        t.kind == Kind::Word && !capital(&t.text) && !RESERVED.contains(&s.as_str()) && !PREPOSITIONS.contains(&s.as_str()) && !OPERATORS.contains(&s.as_str())
    }

    /// The number of words before 'of' in a noun phrase, or 0 if this is not one.
    fn noun_words(&self) -> usize {
        let mut count = 1;
        while self.continues_name(count) {
            count += 1;
        }
        if self.peek().kind == Kind::Word && self.ahead(count).is("of") { count } else { 0 }
    }

    /// Joins words with hyphens, so that "roman numeral" and "roman-numeral" are one name.
    fn join_words(&mut self, count: usize) -> String {
        let words: Vec<String> = (0..count).map(|i| self.ahead(i).string()).collect();
        if count > 1 && words[0] == "raw" {
            self.error(self.pos, "names that begin with 'raw' are private to the runtime", "choose another name");
        }
        self.pos += count;
        words.join("-")
    }

    /// Extends a verb or adjective with the words that follow, if a definition has them.
    fn longest_name(&mut self, kind: &str, first: String) -> String {
        let mut name = first;
        while self.continues_name(0) {
            let longer = format!("{}-{}", name, self.peek().string());
            if !self.signed(&format!("{} {} ", kind, longer)) && !self.signed(&format!("{} {}-", kind, longer)) {
                break;
            }
            name = longer;
            self.pos += 1;
        }
        name
    }

    fn one_word(&self, name: &str) {
        if self.continues_name(0) {
            self.error(self.pos, "the name of a value must be one word", &format!("join the words with a hyphen: {}-{}", name, self.peek().string()));
        }
    }

    fn typ(&mut self) -> String {
        let t = self.peek().clone();
        if t.kind != Kind::Word || !capital(&t.text) {
            self.error(self.pos, &format!("expected a type but found {}", t.show()), "types are Number, Text, Truth, List of Number, or a thing you defined, and begin with a capital letter");
        }
        self.pos += 1;
        let s = t.string();
        if s == "List" {
            self.expect("of", "say what the list holds, for example List of Number");
            return format!("List of {}", self.typ());
        }
        if s == "Map" {
            let hint = "say what the map connects, for example Map of Text to Number";
            self.expect("of", hint);
            let key = self.typ();
            if key != "Text" && key != "Number" {
                self.error(self.pos - 1, &format!("a {} cannot be the key of a map", key), "keys are Text or Number");
            }
            self.expect("to", hint);
            return format!("Map of {} to {}", key, self.typ());
        }
        self.mentions.push((s.clone(), self.pos - 1));
        s
    }

    // ---- First pass: declarations ----

    pub fn load(&mut self, file: &str, source: &[u8]) {
        self.files.push(file.into());
        let start = self.tokens.len();
        lex(file, source, &mut self.tokens);
        self.pos = start;
        while self.peek().kind != Kind::End {
            self.declaration();
        }
    }

    fn uses(&mut self) {
        let t = self.peek().clone();
        if t.kind != Kind::Text {
            self.error(self.pos, "expected a file name in quotation marks", "for example: The program uses \"shapes.epp\".");
        }
        self.pos += 1;
        self.period();
        let path = self.beside(&t.file, &t.string());
        if self.files.contains(&path) {
            return;
        }
        let source = match std::fs::read(&path) {
            Ok(s) => s,
            Err(_) => self.error(self.pos - 2, &format!("cannot read the file \"{}\"", path), "the path is relative to the file that uses it"),
        };
        let back = self.pos;
        self.load(&path, &source);
        self.pos = back;
    }

    /// The path of `name`, seen from the folder that holds `file`.
    pub fn beside(&self, file: &str, name: &str) -> String {
        match file.rfind(|c| c == '/' || c == '\\') {
            Some(i) => format!("{}{}", &file[..=i], name),
            None => name.into(),
        }
    }

    fn sign(&mut self, kind: &str, name: &str, preps: &[String]) {
        let mut signature = format!("{} {} ", kind, name);
        for p in preps {
            signature = signature + p + " ";
        }
        if !self.signatures.contains(&signature) {
            self.signatures.push(signature);
        }
    }

    /// Does any known signature begin like this?
    pub fn signed(&self, start: &str) -> bool {
        let visible = if self.inside_runtime { self.runtime_signatures } else { self.signatures.len() };
        self.signatures[..visible].iter().any(|s| s.starts_with(start))
    }

    fn param(&mut self) -> Param {
        if !self.accept_article() {
            self.error(self.pos, &format!("expected 'a' or 'an' but found {}", self.peek().show()), "introduce each value like this: a Number called size");
        }
        let typ = self.typ();
        self.expect("called", "introduce each value like this: a Number called size");
        let token = self.pos;
        let name = self.name("a value");
        Param { name, typ, token }
    }

    /// A parameter that no verb can follow.
    fn inner_param(&mut self) -> Param {
        let param = self.param();
        self.one_word(&param.name);
        param
    }

    fn skip_to_next_declaration(&mut self) {
        while !(self.peek().first && self.peek().col <= 1) {
            self.pos += 1;
        }
    }

    fn declaration(&mut self) {
        let token = self.pos;
        if !self.peek().first || self.peek().col != 1 {
            self.error(token, "a declaration must start at the left margin", "indent only the body of a definition");
        }
        if self.accept("the") {
            if self.accept("program") {
                if self.accept("uses") {
                    return self.uses();
                }
                let subject = Param { name: "program".into(), typ: "Program".into(), token };
                return self.action(subject);
            }
            let count = self.noun_words();
            if count > 1 {
                let name = self.join_words(count);
                self.pos += 1;
                return self.noun(name, token);
            }
            let name = self.name("a noun or global value");
            if self.accept("of") {
                return self.noun(name, token);
            }
            self.one_word(&name);
            self.expect("is", "outside definitions, write: The limit is 10.");
            if self.globals.iter().any(|g| g.name == name) {
                self.error(token, &format!("'{}' already exists", name), "choose another name");
            }
            self.globals.push(Global { name, token });
            return self.skip_to_next_declaration();
        }
        if self.accept_article() {
            let start = self.pos;
            let typ = self.typ();
            if self.accept("has") {
                self.mentions.pop();
                return self.thing(typ, start);
            }
            self.pos = start;
            self.mentions.pop();
            self.pos -= 1;
            let subject = self.param();
            return self.action(subject);
        }
        self.error(token, &format!("a declaration cannot begin with {}", self.peek().show()), "begin with 'The program runs:', 'The area of a Shape called shape is a Number:', 'A Shape has a Number called width.' or 'The limit is 10.'");
    }

    fn thing(&mut self, name: String, token: usize) {
        if ["Number", "Text", "Truth", "Program", "List", "Map"].contains(&name.as_str()) || self.things.iter().any(|t| t.name == name) {
            self.error(token, &format!("the type '{}' already exists", name), "choose another name");
        }
        let mut fields: Vec<Param> = vec![];
        loop {
            let field = self.inner_param();
            if fields.iter().any(|f| f.name == field.name) {
                self.error(field.token, &format!("'{}' appears twice", field.name), "give each part its own name");
            }
            self.sign("noun", &field.name, &[]);
            fields.push(field);
            let comma = self.accept_mark(",");
            let and = self.accept("and");
            if !comma && !and {
                break;
            }
        }
        self.period();
        self.things.push(Thing { name, fields });
    }

    /// The rest of a verb or adjective definition, after its subject.
    fn action(&mut self, subject: Param) {
        let token = self.pos;
        let mut params = vec![subject];
        let kind = if self.accept("is") { "adjective" } else { "verb" };
        let mut name = self.name(if kind == "verb" { "a verb" } else { "an adjective" });
        if kind == "verb" {
            if OPERATORS.contains(&name.as_str()) {
                self.error(token, &format!("'{}' cannot name a verb", name), "this word is part of the grammar, so choose another");
            }
            if !name.ends_with('s') {
                self.error(token, &format!("the verb '{}' must agree with its subject", name), &format!("write it as in 'the program {}s'", name));
            }
        }
        while self.continues_name(0) {
            name = name + "-" + &self.peek().string();
            self.pos += 1;
        }
        let object = self.peek().is("a") || self.peek().is("an");
        if object {
            params.push(self.inner_param());
        }
        let preps = self.params_after_prepositions(&mut params, false);
        self.sign(kind, &format!("{}{}", name, if object { " *" } else { "" }), &preps);
        let result = if kind == "adjective" { "Truth" } else { "" };
        self.define(kind, name, preps, params, result.into(), token);
    }

    fn noun(&mut self, name: String, token: usize) {
        let mut params = vec![];
        if self.accept("the") {
            self.expect("program", "a noun belongs to 'the program' or to a value such as 'a Text called name'");
            params.push(Param { name: "program".into(), typ: "Program".into(), token });
        } else {
            params.push(self.inner_param());
        }
        let preps = self.params_after_prepositions(&mut params, true);
        self.expect("is", "say what the noun is, for example: The area of a Shape called shape is a Number:");
        if !self.accept_article() {
            self.error(self.pos, "expected 'a' and the type of the noun", "for example: The area of a Shape called shape is a Number:");
        }
        let result = self.typ();
        self.sign("noun", &name, &preps);
        self.define("noun", name, preps, params, result, token);
    }

    fn params_after_prepositions(&mut self, params: &mut Vec<Param>, and: bool) -> Vec<String> {
        let mut preps = vec![];
        while self.preposition() || (and && self.peek().is("and")) {
            preps.push(self.peek().string());
            self.pos += 1;
            params.push(self.inner_param());
        }
        preps
    }

    fn define(&mut self, kind: &'static str, name: String, preps: Vec<String>, params: Vec<Param>, result: String, token: usize) {
        self.expect_mark(":", "a definition ends with a colon, and its body is indented below it");
        for (i, p) in params.iter().enumerate() {
            if params[..i].iter().any(|q| q.name == p.name) {
                self.error(p.token, &format!("'{}' appears twice", p.name), "give each value its own name");
            }
        }
        let types: Vec<&String> = params.iter().map(|p| &p.typ).collect();
        for f in &self.functions {
            if f.kind == kind && f.name == name && f.preps == preps && f.params.iter().map(|p| &p.typ).collect::<Vec<_>>() == types {
                let old = &self.tokens[f.token];
                self.error(token, &format!("this {} is already defined for these types", kind), &format!("the other definition of '{}' is in {}, line {}", name, old.file, old.line));
            }
        }
        self.functions.push(Function { kind, name, preps, params, result, token, body: self.pos });
        self.skip_to_next_declaration();
    }

    // ---- Second pass: sentences ----

    /// An indented block. `col` is the column of the sentence that owns it.
    pub fn block(&mut self, col: usize) -> Node {
        let token = self.pos;
        let own = self.peek().col;
        if !self.peek().first || own <= col {
            self.error(token, "expected an indented block after ':'", "put its sentences on the following lines, four spaces deeper");
        }
        let mut kids = vec![];
        loop {
            let t = self.peek();
            if t.first && t.col < own {
                break;
            }
            if t.first && t.col > own {
                self.error(self.pos, "this sentence is indented too far", "align it with the sentence above it");
            }
            kids.push(self.sentence(own));
        }
        Node { kind: "block", token, kids, ..Default::default() }
    }

    /// The value of a global, after 'is'.
    pub fn sentence_value(&mut self) -> Node {
        let value = self.expression();
        self.period();
        if !self.peek().first || self.peek().col > 1 {
            self.error(self.pos, "a declaration must start at the left margin", "indent only the body of a definition");
        }
        value
    }

    fn sentence(&mut self, col: usize) -> Node {
        let token = self.pos;
        let node = |kind, text: Vec<u8>, kids| Node { kind, text, preps: vec![], token, kids };
        if self.accept("if") {
            let mut kids = vec![self.expression()];
            self.expect_mark(":", "a condition ends with a colon");
            kids.push(self.block(col));
            if self.peek().is("otherwise") && self.peek().first && self.peek().col == col {
                self.pos += 1;
                self.accept_mark(",");
                if self.peek().is("if") {
                    kids.push(self.sentence(col));
                } else {
                    self.expect_mark(":", "write 'Otherwise:' or 'Otherwise, if ...:'");
                    kids.push(self.block(col));
                }
            }
            return node("if", vec![], kids);
        }
        if self.accept("while") {
            let condition = self.expression();
            self.expect_mark(":", "a condition ends with a colon");
            return node("while", vec![], vec![condition, self.block(col)]);
        }
        if self.accept("for") {
            self.expect("each", "write 'For each name in names:' or 'For each i from 1 to 10:'");
            let name = self.name("a loop value");
            let mut kids = vec![];
            let kind = if self.accept("in") {
                kids.push(self.expression());
                "each"
            } else {
                self.expect("from", "write 'For each name in names:' or 'For each i from 1 to 10:'");
                kids.push(self.expression());
                self.expect("to", "a range needs an end, for example: from 1 to 10");
                kids.push(self.expression());
                "range"
            };
            self.expect_mark(":", "a loop's first line ends with a colon");
            kids.push(self.block(col));
            return node(kind, name.into_bytes(), kids);
        }
        if self.peek().is("otherwise") {
            self.error(token, "'Otherwise' does not follow an 'If'", "align it with the 'If' it belongs to");
        }
        if self.peek().is("the") {
            if self.ahead(1).is("answer") {
                self.pos += 2;
                self.expect("is", "write: The answer is 5.");
                let value = self.expression();
                self.period();
                return node("answer", vec![], vec![value]);
            }
            if self.ahead(1).is("work") || self.ahead(1).is("loop") {
                let loops = self.ahead(1).is("loop");
                self.pos += 2;
                let kind = if loops && self.accept("continues") {
                    "continue"
                } else {
                    self.expect("ends", "write 'The work ends.', 'The loop ends.' or 'The loop continues.'");
                    if loops { "break" } else { "return" }
                };
                self.period();
                return node(kind, vec![], vec![]);
            }
        }
        let subject = self.primary();
        let verb = self.peek().clone();
        if self.accept("is") {
            if subject.kind != "variable" {
                self.error(token, "'is' introduces a new name", "use 'becomes' to change something that exists");
            }
            let value = self.expression();
            self.period();
            let back = self.pos;
            self.pos = subject.token;
            self.name("a value");
            self.pos = back;
            return node("declare", subject.text, vec![value]);
        }
        if self.accept("becomes") {
            if subject.kind != "variable" && subject.kind != "noun" {
                self.error(token, "this cannot be changed", "change a name, a part of a thing, or an item of a list");
            }
            let value = self.expression();
            self.period();
            return node("assign", vec![], vec![subject, value]);
        }
        if verb.kind != Kind::Word || RESERVED.contains(&verb.string().as_str()) || OPERATORS.contains(&verb.string().as_str()) || PREPOSITIONS.contains(&verb.string().as_str()) {
            self.error(self.pos, &format!("expected a verb but found {}", verb.show()), "a sentence is a subject, a verb and an object, for example: The program prints total.");
        }
        self.pos += 1;
        if subject.kind == "variable" && (self.peek().is("is") || self.peek().is("becomes")) {
            self.error(self.pos - 1, "the name of a value must be one word", &format!("join the words with a hyphen: {}-{}", subject.name(), verb.string()));
        }
        let name = self.longest_name("verb", verb.string());
        if subject.kind == "program" && name == "sorts" {
            return self.sorting(token);
        }
        let mut kids = vec![subject];
        let mut preps = vec![];
        if !self.preposition() && !self.peek().is_mark(".") {
            kids.push(self.expression());
        }
        while self.preposition() {
            preps.push(self.peek().string());
            self.pos += 1;
            kids.push(self.expression());
        }
        self.period();
        Node { kind: "act", text: name.into_bytes(), preps, token, kids }
    }

    /// The rest of 'The program sorts players by falling score.' The second child
    /// is the noun phrase to compare, applied to a hidden name for each item.
    fn sorting(&mut self, token: usize) -> Node {
        let leaf = |kind, text: &str| Node { kind, text: text.into(), token, ..Default::default() };
        let mut result = leaf("sort", "rising");
        let list = self.expression();
        let mut key = leaf("variable", "raw-item");
        if self.accept("by") {
            if (self.peek().is("falling") || self.peek().is("rising")) && self.continues_name(1) {
                result.text = self.peek().text.clone();
                self.pos += 1;
            }
            let mut count = 0;
            while self.continues_name(count) {
                count += 1;
            }
            if count == 0 {
                self.error(self.pos, &format!("expected a noun but found {}", self.peek().show()), "for example: The program sorts players by falling score.");
            }
            let start = self.pos;
            let name = self.join_words(count);
            if !self.signed(&format!("noun {} ", name)) {
                self.error(start, &format!("nothing defines the noun '{}'", name), "sort by a part of a thing or by a noun, for example: The program sorts words by length.");
            }
            let mut noun = leaf("noun", &name);
            noun.token = start;
            noun.kids.push(key);
            self.arguments(&mut noun);
            key = noun;
        }
        self.period();
        result.kids = vec![list, key];
        result
    }

    pub fn expression(&mut self) -> Node {
        let mut left = self.negation();
        let token = self.pos;
        let op = if self.peek().is("and") { "and" } else { "or" };
        while self.accept(op) {
            let right = self.negation();
            left = Node { kind: op, token, kids: vec![left, right], ..Default::default() };
        }
        if self.peek().is("and") || self.peek().is("or") {
            self.error(self.pos, "'and' and 'or' are mixed", "add parentheses to show which belongs together");
        }
        left
    }

    fn negation(&mut self) -> Node {
        let token = self.pos;
        if self.accept("not") {
            let inner = self.negation();
            return Node { kind: "not", token, kids: vec![inner], ..Default::default() };
        }
        self.comparison()
    }

    fn comparison(&mut self) -> Node {
        let mut left = self.joined();
        while self.peek().is("is") {
            left = self.compared(left);
        }
        left
    }

    fn compared(&mut self, left: Node) -> Node {
        let token = self.pos;
        self.pos += 1;
        self.predicate(left, token, false)
    }

    /// What follows 'is' or 'that are'. After 'that are', a comparison takes one simple value.
    fn predicate(&mut self, left: Node, token: usize, short: bool) -> Node {
        let negative = self.accept("not");
        let word = self.peek().clone();
        let next = self.ahead(1).string();
        let mut result = Node { token, ..Default::default() };
        let two = match (word.string().as_str(), next.as_str()) {
            ("greater", "than") => "greater",
            ("less", "than") => "less",
            ("at", "least") => "least",
            ("at", "most") => "most",
            _ => "",
        };
        let adjective = word.kind == Kind::Word
            && (self.signed(&format!("adjective {} ", word.string())) || (self.signed(&format!("adjective {}-{}", word.string(), next)) && self.ahead(1).kind == Kind::Word));
        if !two.is_empty() {
            self.pos += 2;
            result.kind = "compare";
            result.text = two.into();
            result.kids = vec![left, if short { self.argument() } else { self.joined() }];
        } else if adjective {
            self.pos += 1;
            result.kind = "adjective";
            result.text = self.longest_name("adjective", word.string()).into_bytes();
            result.kids = vec![left];
            self.arguments(&mut result);
        } else {
            result.kind = "compare";
            result.text = "same".into();
            result.kids = vec![left, if short { self.argument() } else { self.joined() }];
        }
        if negative {
            result = Node { kind: "not", token, kids: vec![result], ..Default::default() };
        }
        result
    }

    /// Can the next word begin the object of an adjective?
    fn starts_value(&self) -> bool {
        let t = self.peek();
        !(t.is("and") || t.is("or") || self.preposition() || (t.kind == Kind::Mark && !t.is_mark("(")))
    }

    /// Reads the object, if any, and a simple value after each preposition that the word can take.
    fn arguments(&mut self, node: &mut Node) {
        let mut signature = format!("{} {} ", node.kind, node.name());
        let object = format!("{}* ", signature);
        if self.signed(&object) && self.starts_value() {
            signature = object;
            let value = self.argument();
            node.kids.push(value);
        }
        while self.peek().kind == Kind::Word {
            let longer = format!("{}{} ", signature, self.peek().string());
            if !self.signed(&longer) {
                break;
            }
            signature = longer;
            node.preps.push(self.peek().string());
            self.pos += 1;
            let value = self.argument();
            node.kids.push(value);
        }
        if !self.signatures.contains(&signature) {
            let full = self.signatures.iter().find(|s| s.starts_with(&signature)).unwrap();
            let next = full[signature.len()..].split(' ').next().unwrap();
            if next == "*" {
                self.error(self.pos, &format!("expected a value but found {}", self.peek().show()), &format!("'{}' needs an object here", node.name()));
            }
            self.error(self.pos, &format!("expected '{}' but found {}", next, self.peek().show()), &format!("'{}' needs '{}' and a value here", node.name(), next));
        }
    }

    fn joined(&mut self) -> Node {
        let mut left = self.sum();
        loop {
            let token = self.pos;
            if !self.accept("followed") {
                return left;
            }
            self.expect("by", "write: first followed by second");
            let right = self.sum();
            left = Node { kind: "join", token, kids: vec![left, right], ..Default::default() };
        }
    }

    fn sum(&mut self) -> Node {
        let mut left = self.product();
        loop {
            let token = self.pos;
            let op = if self.accept("plus") {
                "plus"
            } else if self.accept("minus") {
                "minus"
            } else {
                return left;
            };
            let right = self.product();
            left = Node { kind: "math", text: op.into(), token, kids: vec![left, right], preps: vec![] };
        }
    }

    fn product(&mut self) -> Node {
        let mut left = self.primary();
        loop {
            let token = self.pos;
            let op = if self.accept("times") {
                "times"
            } else if self.accept("divided") {
                self.expect("by", "write: total divided by count");
                "divided"
            } else if self.accept("modulo") {
                "modulo"
            } else {
                return left;
            };
            let right = self.primary();
            left = Node { kind: "math", text: op.into(), token, kids: vec![left, right], preps: vec![] };
        }
    }

    fn primary(&mut self) -> Node {
        let value = self.simple_value();
        self.filtered(value)
    }

    /// A value inside a noun phrase. 'that' belongs to the nearest phrase that begins
    /// with 'the', so in 'the badges of player that are long' it is not about the player.
    fn argument(&mut self) -> Node {
        let phrase = self.peek().is("the") || self.peek().is_mark("(");
        let value = self.simple_value();
        if phrase { self.filtered(value) } else { value }
    }

    /// Reads any 'that are ...' after a list. The second child is a condition about
    /// a hidden name for each item.
    fn filtered(&mut self, list: Node) -> Node {
        let mut list = list;
        while self.accept("that") {
            self.expect("are", "write for example: the players that are victorious");
            loop {
                let token = self.pos;
                let name = format!("raw-item-{}", token).into_bytes();
                let item = Node { kind: "variable", text: name.clone(), token, ..Default::default() };
                let condition = self.predicate(item, token, true);
                list = Node { kind: "filter", text: name, token, kids: vec![list, condition], preps: vec![] };
                if !(self.peek().is("and") && self.ahead(1).is("are")) {
                    break;
                }
                self.pos += 2;
            }
        }
        list
    }

    fn simple_value(&mut self) -> Node {
        let token = self.pos;
        let t = self.peek().clone();
        let leaf = |kind, text| Node { kind, text, token, ..Default::default() };
        if self.accept_mark("(") {
            let inner = self.expression();
            self.expect_mark(")", "close the parenthesis");
            return inner;
        }
        self.pos += 1;
        match t.kind {
            Kind::Number => return leaf("number", t.text),
            Kind::Text => return leaf("text", t.text),
            Kind::Word => {}
            _ => self.error(token, &format!("expected a value but found {}", t.show()), "a value is a number, a text, a name, 'the noun of value' or a parenthesized expression"),
        }
        if t.is("true") || t.is("false") {
            return leaf("truth", t.text);
        }
        if t.is("an") || (t.is("a") && (self.peek().is("new") || (self.peek().kind == Kind::Word && capital(&self.peek().text)))) {
            self.expect("new", "to create a value, write for example: a new List of Number");
            return self.creation(token);
        }
        if t.is("the") {
            if self.accept("program") {
                return leaf("program", vec![]);
            }
            let count = self.noun_words();
            if count == 0 {
                let name = self.name("a value");
                return Node { kind: "variable", text: name.into_bytes(), token: self.pos - 1, ..Default::default() };
            }
            let word = self.join_words(count);
            self.pos += 1;
            if word == "raw-windows-call" {
                return self.windows_call(token);
            }
            let mut node = leaf("noun", word.clone().into_bytes());
            if !self.signed(&format!("noun {} ", word)) {
                self.error(token, &format!("nothing defines the noun '{}'", word), &format!("define it: The {} of a Text called text is a Number:", word));
            }
            node.kids.push(self.argument());
            self.arguments(&mut node);
            return node;
        }
        self.pos = token;
        let name = self.name("a value");
        if self.peek().is("of") {
            self.error(token, "a noun phrase needs an article", &format!("write 'the {} of ...'", name));
        }
        leaf("variable", name.into_bytes())
    }

    fn creation(&mut self, token: usize) -> Node {
        let typ = self.typ();
        let mut node = Node { kind: "create", text: typ.clone().into_bytes(), token, ..Default::default() };
        if typ.starts_with("List of ") {
            node.kind = "list";
            if self.accept("with") {
                loop {
                    node.kids.push(self.sum());
                    let comma = self.accept_mark(",");
                    let and = self.accept("and");
                    if !comma && !and {
                        break;
                    }
                }
            }
            return node;
        }
        if typ.starts_with("Map of ") {
            node.kind = "map";
            return node;
        }
        let fields = match self.things.iter().find(|t| t.name == typ) {
            Some(t) => t.fields.clone(),
            None => self.error(token, &format!("cannot create a new {}", typ), "only lists and things you defined with 'has' can be created"),
        };
        let all: Vec<&str> = fields.iter().map(|f| f.name.as_str()).collect();
        let hint = format!("a {} has: {}", typ, all.join(", "));
        self.expect("with", &hint);
        for i in 0..fields.len() {
            if i > 0 {
                let comma = self.accept_mark(",");
                let and = self.accept("and");
                if !comma && !and {
                    self.error(self.pos, &format!("this new {} is missing some parts", typ), &hint);
                }
            }
            let at = self.pos;
            let name = self.name("a part");
            if !fields.iter().any(|f| f.name == name) {
                self.error(at, &format!("a {} has no part called '{}'", typ, name), &hint);
            }
            if node.kids.iter().any(|k| k.name() == name) {
                self.error(at, &format!("'{}' appears twice", name), &hint);
            }
            let value = self.joined();
            node.kids.push(Node { kind: "part", text: name.into_bytes(), token: at, kids: vec![value], preps: vec![] });
        }
        node
    }

    fn windows_call(&mut self, token: usize) -> Node {
        let mut node = Node { kind: "windows", text: self.peek().text.clone(), token, ..Default::default() };
        self.pos += 1;
        if self.accept("with") {
            loop {
                node.kids.push(self.sum());
                if !self.accept_mark(",") {
                    break;
                }
            }
        }
        node
    }
}

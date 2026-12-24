//! Checks types and emits x86-64 machine code.
//!
//! Every value is 8 bytes. An expression leaves its value in rax. Arguments are
//! pushed from left to right, and the caller removes them.

use crate::parser::{Function, Node, Param, Parser};

struct Local {
    name: String,
    typ: String,
    /// Relative to rbp.
    offset: i32,
    /// Loop values cannot be changed by the program.
    fixed: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Target {
    Function,
    Literal,
    Global,
    Import,
}

pub struct Fixup {
    pub at: usize,
    pub target: Target,
    /// A function's number, or an offset within its area.
    pub value: usize,
}

pub struct Emitter {
    pub parser: Parser,
    pub code: Vec<u8>,
    pub literals: Vec<u8>,
    pub imports: Vec<String>,
    pub fixups: Vec<Fixup>,
    pub starts: Vec<usize>,
    pub global_types: Vec<String>,
    known_literals: Vec<(Vec<u8>, usize)>,
    locals: Vec<Local>,
    slots: i32,
    most_slots: i32,
    breaks: Vec<usize>,
    continues: Vec<usize>,
    loops: usize,
    /// The function being compiled, or none for the start of the program.
    current: Option<Function>,
}

fn element(typ: &str) -> Option<&str> {
    typ.strip_prefix("List of ")
}

/// The types of the keys and values of a map.
fn map_types(typ: &str) -> Option<(&str, &str)> {
    typ.strip_prefix("Map of ")?.split_once(" to ")
}

fn simple(n: &Node) -> bool {
    n.kind == "number" || n.kind == "variable"
}

impl Emitter {
    pub fn new(parser: Parser) -> Self {
        Emitter {
            parser,
            code: vec![],
            literals: vec![],
            imports: vec![],
            fixups: vec![],
            starts: vec![],
            global_types: vec![],
            known_literals: vec![],
            locals: vec![],
            slots: 0,
            most_slots: 0,
            breaks: vec![],
            continues: vec![],
            loops: 0,
            current: None,
        }
    }

    pub fn program(&mut self) {
        for (name, token) in self.parser.mentions.clone() {
            if !["Number", "Text", "Truth"].contains(&name.as_str()) && !self.parser.things.iter().any(|t| t.name == name) {
                self.parser.error(token, &format!("nothing defines the type '{}'", name), &format!("define it: A {} has a Number called size.", name));
            }
        }
        self.bytes(&[0x55, 0x48, 0x89, 0xE5, 0x48, 0x81, 0xEC]);
        let frame = self.code.len();
        self.int(0);
        for global in self.parser.globals.clone() {
            self.parser.pos = global.token + 3;
            self.parser.inside_runtime = self.global_types.len() < self.parser.runtime_globals;
            let value = self.parser.sentence_value();
            let typ = self.expression(&value);
            self.rip(&[0x48, 0x89, 0x05], Target::Global, self.global_types.len() * 8);
            self.global_types.push(typ);
        }
        let main = match self.find("verb", "runs", &[], &["Program".into()]) {
            Some(f) => f,
            None => self.parser.error(self.parser.tokens.len() - 1, "the program does not say what it does", "add a definition that begins with 'The program runs:'"),
        };
        self.number(0);
        self.push();
        self.call(main, 1);
        self.number(0);
        self.push();
        self.number(0);
        self.push();
        let exit = self.runtime("exits");
        self.call(exit, 2);
        self.patch(frame, self.most_slots * 8);
        for f in self.parser.functions.clone() {
            self.function(f);
        }
    }

    fn function(&mut self, f: Function) {
        self.starts.push(self.code.len());
        self.parser.inside_runtime = self.parser.tokens[f.token].file == crate::RUNTIME_NAME;
        self.locals.clear();
        self.slots = 0;
        self.most_slots = 0;
        let count = f.params.len();
        for (i, p) in f.params.iter().enumerate() {
            if p.typ != "Program" {
                self.check_new_name(&p.name, p.token);
                self.locals.push(Local { name: p.name.clone(), typ: p.typ.clone(), offset: 8 + 8 * (count - i) as i32, fixed: false });
            }
        }
        self.bytes(&[0x55, 0x48, 0x89, 0xE5, 0x48, 0x81, 0xEC]);
        let frame = self.code.len();
        self.int(0);
        self.current = Some(f.clone());
        self.parser.pos = f.body;
        let body = self.parser.block(1);
        self.block(&body);
        if !f.result.is_empty() && !self.finishes(&body) {
            self.parser.error(f.token, &format!("'{}' can end without an answer", f.name), "make every path reach 'The answer is ...' or 'The program fails with ...'");
        }
        self.bytes(&[0xC9, 0xC3]);
        if self.most_slots > 500 {
            self.parser.error(f.token, "this definition introduces too many names", "split it into smaller definitions");
        }
        self.patch(frame, self.most_slots * 8);
    }

    /// Does every path through this block give an answer or stop the program?
    fn finishes(&self, block: &Node) -> bool {
        let last = match block.kids.last() {
            Some(n) => n,
            None => return false,
        };
        match last.kind {
            "answer" => true,
            "act" => last.kids[0].kind == "program" && (last.text == b"fails" || last.text == b"exits"),
            "if" => {
                last.kids.len() == 3
                    && self.finishes(&last.kids[1])
                    && (if last.kids[2].kind == "if" { self.finishes(&Node { kind: "block", kids: vec![last.kids[2].clone()], ..Default::default() }) } else { self.finishes(&last.kids[2]) })
            }
            _ => false,
        }
    }

    // ---- Machine code helpers ----

    fn bytes(&mut self, b: &[u8]) {
        self.code.extend_from_slice(b);
    }
    fn int(&mut self, v: i32) {
        self.bytes(&v.to_le_bytes());
    }
    fn patch(&mut self, at: usize, v: i32) {
        self.code[at..at + 4].copy_from_slice(&v.to_le_bytes());
    }
    fn push(&mut self) {
        self.bytes(&[0x50]);
    }
    fn number(&mut self, v: i64) {
        self.load_number(v, 0);
    }
    /// Register 0 is rax and register 1 is rcx.
    fn load_number(&mut self, v: i64, register: u8) {
        if (0..=0x7FFF_FFFF).contains(&v) {
            self.bytes(&[0xB8 + register]);
            self.int(v as i32);
        } else {
            self.bytes(&[0x48, 0xB8 + register]);
            self.bytes(&v.to_le_bytes());
        }
    }
    /// An instruction that names a location relative to the next instruction.
    fn rip(&mut self, op: &[u8], target: Target, value: usize) {
        self.bytes(op);
        self.fixups.push(Fixup { at: self.code.len(), target, value });
        self.int(0);
    }
    fn local(&mut self, op: &[u8], offset: i32) {
        self.bytes(op);
        self.int(offset);
    }
    fn store_local(&mut self, offset: i32) {
        self.local(&[0x48, 0x89, 0x85], offset);
    }
    fn jump(&mut self, op: &[u8]) -> usize {
        self.bytes(op);
        self.int(0);
        self.code.len() - 4
    }
    fn land(&mut self, at: usize) {
        self.patch(at, (self.code.len() - at - 4) as i32);
    }
    fn jump_back(&mut self, to: usize) {
        self.bytes(&[0xE9]);
        self.int(to as i32 - self.code.len() as i32 - 4);
    }
    fn call(&mut self, function: usize, arguments: usize) {
        self.rip(&[0xE8], Target::Function, function);
        if arguments > 0 {
            self.bytes(&[0x48, 0x81, 0xC4]);
            self.int(arguments as i32 * 8);
        }
    }
    fn find(&self, kind: &str, name: &str, preps: &[String], types: &[String]) -> Option<usize> {
        self.parser.functions.iter().position(|f| {
            f.kind == kind && f.name == name && f.preps == preps && f.params.len() == types.len() && f.params.iter().zip(types).all(|(p, t)| p.typ == *t)
        })
    }
    fn runtime(&self, name: &str) -> usize {
        self.parser.functions.iter().position(|f| f.name == name).expect("runtime function")
    }
    fn call_runtime(&mut self, name: &str, arguments: usize) {
        let f = self.runtime(name);
        self.call(f, arguments);
    }
    fn literal(&mut self, text: &[u8]) {
        let known = self.known_literals.iter().find(|(t, _)| t == text).map(|k| k.1);
        let offset = known.unwrap_or_else(|| {
            let offset = self.literals.len();
            self.literals.extend_from_slice(&(text.len() as u64).to_le_bytes());
            self.literals.extend_from_slice(text);
            self.literals.push(0);
            while self.literals.len() % 8 != 0 {
                self.literals.push(0);
            }
            self.known_literals.push((text.to_vec(), offset));
            offset
        });
        self.rip(&[0x48, 0x8D, 0x05], Target::Literal, offset);
    }
    /// The source position, as text for a message at run time.
    fn place(&mut self, token: usize) {
        let t = &self.parser.tokens[token];
        let s = format!("{}, line {}", t.file, t.line);
        self.literal(s.as_bytes());
    }
    /// 13 bytes that report a failure.
    fn trap(&mut self, name: &str, token: usize) {
        self.place(token);
        self.push();
        let f = self.runtime(name);
        self.rip(&[0xE8], Target::Function, f);
    }
    /// With a container in rcx and a position in rax, makes the position count from zero.
    fn check_position(&mut self, token: usize) {
        self.bytes(&[0x48, 0xFF, 0xC8, 0x48, 0x3B, 0x01, 0x72, 0x12, 0x51, 0x48, 0xFF, 0xC0, 0x50]);
        self.trap("raw-misses", token);
    }

    // ---- Names ----

    fn check_new_name(&self, name: &str, token: usize) {
        if self.lookup(name).is_some() {
            self.parser.error(token, &format!("'{}' already exists", name), &format!("write '{} becomes ...' to change it, or choose another name", name));
        }
        if self.parser.signed(&format!("adjective {} ", name)) {
            self.parser.error(token, &format!("'{}' is already an adjective", name), "choose another name");
        }
    }
    /// The type, the offset, whether it is global, and whether it is fixed.
    fn lookup(&self, name: &str) -> Option<(String, i32, bool, bool)> {
        if let Some(l) = self.locals.iter().rev().find(|l| l.name == name) {
            return Some((l.typ.clone(), l.offset, false, l.fixed));
        }
        let i = self.parser.globals.iter().position(|g| g.name == name)?;
        if self.parser.inside_runtime && i >= self.parser.runtime_globals {
            return None;
        }
        let typ = self.global_types.get(i)?;
        Some((typ.clone(), i as i32 * 8, true, false))
    }
    fn variable(&self, n: &Node) -> (String, i32, bool, bool) {
        let name = n.name();
        match self.lookup(&name) {
            Some(v) => v,
            None => {
                let hint = if name == "minus" { "to make a value negative, write: 0 minus value".to_string() } else if name.contains('-') { "names may contain hyphens, so write 'minus' with spaces to subtract".to_string() } else { format!("introduce it first: {} is 0.", name) };
                self.parser.error(n.token, &format!("nothing is called '{}' here", name), &hint)
            }
        }
    }
    fn slot(&mut self) -> i32 {
        self.slots += 1;
        self.most_slots = self.most_slots.max(self.slots);
        -8 * self.slots
    }
    fn declare(&mut self, name: String, typ: String, fixed: bool) -> i32 {
        let offset = self.slot();
        self.locals.push(Local { name, typ, offset, fixed });
        offset
    }

    // ---- Sentences ----

    fn block(&mut self, b: &Node) {
        let (names, slots) = (self.locals.len(), self.slots);
        for s in &b.kids {
            self.sentence(s);
        }
        self.locals.truncate(names);
        self.slots = slots;
    }

    fn want(&mut self, n: &Node, typ: &str, what: &str) {
        let found = self.expression(n);
        self.must(n.token, &found, typ, what);
    }
    fn must(&self, token: usize, found: &str, typ: &str, what: &str) {
        if found != typ {
            let hint = match (typ, found) {
                ("Text", "Number") | ("Text", "Truth") => "convert it: the text of value",
                ("Number", "Text") => "convert it: the number of value",
                _ => "values never change type by themselves",
            };
            self.parser.error(token, &format!("{} must be a {}, but this is a {}", what, typ, found), hint);
        }
    }

    fn sentence(&mut self, n: &Node) {
        match n.kind {
            "block" => self.block(n),
            "if" => {
                self.want(&n.kids[0], "Truth", "a condition");
                self.bytes(&[0x48, 0x85, 0xC0]);
                let no = self.jump(&[0x0F, 0x84]);
                self.block(&n.kids[1]);
                if n.kids.len() == 3 {
                    let end = self.jump(&[0xE9]);
                    self.land(no);
                    self.sentence(&n.kids[2]);
                    self.land(end);
                } else {
                    self.land(no);
                }
            }
            "while" => {
                let top = self.code.len();
                self.want(&n.kids[0], "Truth", "a condition");
                self.bytes(&[0x48, 0x85, 0xC0]);
                let end = self.jump(&[0x0F, 0x84]);
                let marks = self.loop_body(&n.kids[1]);
                self.jump_back(top);
                self.land(end);
                self.end_loop(marks);
            }
            "each" => {
                let (names, slots) = (self.locals.len(), self.slots);
                let mut typ = self.expression(&n.kids[0]);
                if let Some((key, _)) = map_types(&typ) {
                    typ = format!("List of {}", key);
                    self.push();
                    self.call_runtime("raw-keys", 1);
                }
                let item = match element(&typ) {
                    Some(t) => t.to_string(),
                    None => self.parser.error(n.kids[0].token, &format!("'For each' needs a list, but this is a {}", typ), "to count, write: For each i from 1 to 10:"),
                };
                let list = self.slot();
                self.store_local(list);
                self.check_new_name(&n.name(), n.token);
                let walk = self.start_walk(list, n.name(), item);
                let marks = self.loop_body(&n.kids[1]);
                self.finish_walk(walk);
                self.end_loop(marks);
                self.locals.truncate(names);
                self.slots = slots;
            }
            "sort" => self.sort(n),
            "range" => {
                let (names, slots) = (self.locals.len(), self.slots);
                self.want(&n.kids[0], "Number", "the start of a range");
                let value = self.slot();
                self.store_local(value);
                self.want(&n.kids[1], "Number", "the end of a range");
                let limit = self.slot();
                self.store_local(limit);
                self.check_new_name(&n.name(), n.token);
                self.locals.push(Local { name: n.name(), typ: "Number".into(), offset: value, fixed: true });
                self.local(&[0x48, 0x8B, 0x85], value);
                self.local(&[0x48, 0x3B, 0x85], limit);
                let none = self.jump(&[0x0F, 0x8F]);
                let top = self.code.len();
                let marks = self.loop_body(&n.kids[2]);
                self.local(&[0x48, 0x8B, 0x85], value);
                self.local(&[0x48, 0x3B, 0x85], limit);
                let end = self.jump(&[0x0F, 0x8D]);
                self.local(&[0x48, 0xFF, 0x85], value);
                self.jump_back(top);
                self.land(none);
                self.land(end);
                self.end_loop(marks);
                self.locals.truncate(names);
                self.slots = slots;
            }
            "break" | "continue" => {
                if self.loops == 0 {
                    self.parser.error(n.token, "there is no loop here", "use this only inside 'While' or 'For each'");
                }
                let j = self.jump(&[0xE9]);
                if n.kind == "break" {
                    self.breaks.push(j);
                } else {
                    self.continues.push(j);
                }
            }
            "answer" => {
                let result = self.current.as_ref().unwrap().result.clone();
                if result.is_empty() {
                    self.parser.error(n.token, "a verb has no answer", "write 'The work ends.' to stop early, or define a noun: The total of a List of Number called list is a Number:");
                }
                self.want(&n.kids[0], &result, "the answer");
                self.bytes(&[0xC9, 0xC3]);
            }
            "return" => {
                if !self.current.as_ref().unwrap().result.is_empty() {
                    self.parser.error(n.token, "this definition must give an answer", "write 'The answer is ...'");
                }
                self.bytes(&[0xC9, 0xC3]);
            }
            "declare" => {
                self.check_new_name(&n.name(), n.token);
                let typ = self.expression(&n.kids[0]);
                if typ == "Program" {
                    self.parser.error(n.token, "the program is not a value", "use it only as a subject");
                }
                let offset = self.declare(n.name(), typ, false);
                self.store_local(offset);
            }
            "assign" => self.assign(n),
            "act" => self.act(n),
            _ => unreachable!(),
        }
    }

    /// Begins a loop over the list in a slot, and introduces a name for each item.
    /// Returns the index, the top of the loop, and the jump to its end.
    fn start_walk(&mut self, list: i32, name: String, item: String) -> (i32, usize, usize) {
        self.number(0);
        let index = self.slot();
        self.store_local(index);
        let value = self.declare(name, item, true);
        let top = self.code.len();
        self.local(&[0x48, 0x8B, 0x85], list);
        self.local(&[0x48, 0x8B, 0x8D], index);
        self.bytes(&[0x48, 0x3B, 0x08]);
        let end = self.jump(&[0x0F, 0x8D]);
        self.bytes(&[0x48, 0x8B, 0x40, 0x10, 0x48, 0x8B, 0x04, 0xC8]);
        self.store_local(value);
        (index, top, end)
    }
    fn finish_walk(&mut self, walk: (i32, usize, usize)) {
        self.local(&[0x48, 0xFF, 0x85], walk.0);
        self.jump_back(walk.1);
        self.land(walk.2);
    }

    /// Makes a new list of the items for which a condition is true.
    fn filter(&mut self, n: &Node) -> String {
        let (names, slots) = (self.locals.len(), self.slots);
        let typ = self.expression(&n.kids[0]);
        let item = match element(&typ) {
            Some(t) => t.to_string(),
            None => self.parser.error(n.token, &format!("'that are' chooses items of a list, but this is a {}", typ), "write 'the' before the list, as in 'the length of the players that are ready', or put parentheses around it"),
        };
        let list = self.slot();
        self.store_local(list);
        self.number(0);
        self.push();
        self.call_runtime("raw-list", 1);
        let result = self.slot();
        self.store_local(result);
        let walk = self.start_walk(list, n.name(), item);
        self.want(&n.kids[1], "Truth", "a condition");
        self.bytes(&[0x48, 0x85, 0xC0]);
        let no = self.jump(&[0x0F, 0x84]);
        self.local(&[0x48, 0x8B, 0x85], result);
        self.push();
        let (_, value, _, _) = self.lookup(&n.name()).unwrap();
        self.local(&[0x48, 0x8B, 0x85], value);
        self.push();
        self.call_runtime("raw-gains", 2);
        self.land(no);
        self.finish_walk(walk);
        self.local(&[0x48, 0x8B, 0x85], result);
        self.locals.truncate(names);
        self.slots = slots;
        typ
    }

    /// Makes a list of what to compare, and then sorts both lists together.
    fn sort(&mut self, n: &Node) {
        let (names, slots) = (self.locals.len(), self.slots);
        let typ = self.expression(&n.kids[0]);
        let item = match element(&typ) {
            Some(t) => t.to_string(),
            None => self.parser.error(n.kids[0].token, &format!("only a list can be sorted, but this is a {}", typ), "to sort a map, sort its keys: names is the keys of ages."),
        };
        let list = self.slot();
        self.store_local(list);
        self.number(0);
        self.push();
        self.call_runtime("raw-list", 1);
        let ranks = self.slot();
        self.store_local(ranks);
        let walk = self.start_walk(list, "raw-item".into(), item);
        self.local(&[0x48, 0x8B, 0x85], ranks);
        self.push();
        let rank = self.expression(&n.kids[1]);
        if rank != "Number" && rank != "Text" {
            self.parser.error(n.kids[1].token, &format!("a {} has no order", rank), "sort by a Number or a Text, for example: The program sorts players by score.");
        }
        self.push();
        self.call_runtime("raw-gains", 2);
        self.finish_walk(walk);
        for slot in [list, ranks] {
            self.local(&[0x48, 0x8B, 0x85], slot);
            self.push();
        }
        for flag in [rank == "Text", n.text == b"falling"] {
            self.number(flag as i64);
            self.push();
        }
        self.call_runtime("raw-sorts", 4);
        self.locals.truncate(names);
        self.slots = slots;
    }

    fn loop_body(&mut self, body: &Node) -> (usize, usize) {
        let marks = (self.breaks.len(), self.continues.len());
        self.loops += 1;
        self.block(body);
        self.loops -= 1;
        while self.continues.len() > marks.1 {
            let at = self.continues.pop().unwrap();
            self.land(at);
        }
        marks
    }
    fn end_loop(&mut self, marks: (usize, usize)) {
        while self.breaks.len() > marks.0 {
            let at = self.breaks.pop().unwrap();
            self.land(at);
        }
    }

    fn assign(&mut self, n: &Node) {
        let (target, value) = (&n.kids[0], &n.kids[1]);
        if target.kind == "variable" {
            let (typ, offset, global, fixed) = self.variable(target);
            if fixed {
                self.parser.error(n.token, "a loop value cannot be changed", "copy it to another name first");
            }
            self.want(value, &typ, "the new value");
            if global {
                self.rip(&[0x48, 0x89, 0x05], Target::Global, offset as usize);
            } else {
                self.store_local(offset);
            }
            return;
        }
        let name = target.name();
        let owner = self.expression(&target.kids[0]);
        self.push();
        if name == "item" && target.preps == ["at"] && element(&owner).is_some() {
            self.want(&target.kids[1], "Number", "a position");
            self.push();
            self.want(value, element(&owner).unwrap(), "the new value");
            self.bytes(&[0x48, 0x89, 0xC2, 0x58, 0x59]);
            self.check_position(target.token);
            self.bytes(&[0x48, 0x8B, 0x49, 0x10, 0x48, 0x89, 0x14, 0xC1]);
        } else if name == "value" && target.preps == ["in"] {
            let typ = self.expression(&target.kids[1]);
            let (key, held) = match map_types(&typ) {
                Some(t) => t,
                None => self.parser.error(n.token, &format!("the value in a {} cannot be changed", typ), "write: The value of key in map becomes 5."),
            };
            self.must(target.kids[0].token, &owner, key, "the key");
            self.push();
            self.want(value, held, "the new value");
            self.push();
            self.call_runtime("raw-enters", 3);
        } else if name == "raw-word" || name == "raw-byte" {
            self.want(value, "Number", "the new value");
            self.bytes(&[0x59]);
            self.bytes(if name == "raw-word" { &[0x48, 0x89, 0x01] } else { &[0x88, 0x01] });
        } else if let Some((offset, typ)) = self.field(&owner, &name).filter(|_| target.preps.is_empty()) {
            self.want(value, &typ, "the new value");
            self.bytes(&[0x59, 0x48, 0x89, 0x81]);
            self.int(offset);
        } else {
            self.parser.error(n.token, &format!("the {} of a {} cannot be changed", name, owner), "change a name, a part of a thing, or an item of a list");
        }
    }

    fn field(&self, owner: &str, name: &str) -> Option<(i32, String)> {
        let thing = self.parser.things.iter().find(|t| t.name == owner)?;
        let i = thing.fields.iter().position(|f| f.name == name)?;
        Some((i as i32 * 8, thing.fields[i].typ.clone()))
    }

    fn act(&mut self, n: &Node) {
        let mut types = vec![];
        for k in &n.kids {
            types.push(self.expression(k));
            self.push();
        }
        let name = n.name();
        if let Some(item) = element(&types[0]) {
            if name == "gains" && types.len() == 2 && n.preps.is_empty() {
                self.must(n.kids[1].token, &types[1], item, "the new item");
                let f = self.runtime("raw-gains");
                return self.call(f, 2);
            }
            if name == "shrinks" && types.len() == 2 && n.preps == ["to"] {
                self.must(n.kids[1].token, &types[1], "Number", "the new length");
                self.place(n.token);
                self.push();
                let f = self.runtime("raw-shrinks");
                return self.call(f, 3);
            }
        }
        if let Some((key, value)) = map_types(&types[0]) {
            if name == "loses" && types.len() == 2 && n.preps.is_empty() {
                self.must(n.kids[1].token, &types[1], key, "the key");
                return self.call_runtime("raw-loses", 2);
            }
            if name == "starts" && types.len() == 3 && n.preps == ["at"] {
                self.must(n.kids[1].token, &types[1], key, "the key");
                self.must(n.kids[2].token, &types[2], value, "the first value");
                return self.call_runtime("raw-starts", 3);
            }
        }
        if name == "reverses" && types.len() == 2 && types[0] == "Program" && element(&types[1]).is_some() {
            return self.call_runtime("raw-reverses", 2);
        }
        self.resolve("verb", n, &types);
    }

    /// Calls the definition that fits the types of the pushed values.
    fn resolve(&mut self, kind: &str, n: &Node, types: &[String]) -> String {
        let name = n.name();
        if let Some(i) = self.find(kind, &name, &n.preps, types) {
            let f = &self.parser.functions[i];
            let result = f.result.clone();
            let inside = self.current.is_some();
            if !inside && self.parser.tokens[f.token].file != crate::RUNTIME_NAME {
                self.parser.error(n.token, "a global value cannot depend on your own definitions", "start with a simple value, and change it in 'The program runs:'");
            }
            self.call(i, types.len());
            return result;
        }
        let known: Vec<String> = self
            .parser
            .functions
            .iter()
            .filter(|f| f.kind == kind && f.name == name)
            .map(|f| describe(kind, &name, &f.preps, &f.params.iter().map(|p: &Param| p.typ.clone()).collect::<Vec<_>>()))
            .collect();
        let hint = if !known.is_empty() {
            format!("these exist: {}", known.join("; "))
        } else if kind == "verb" {
            format!("define it: A Text called text {}:", name)
        } else {
            "check the type of the value".to_string()
        };
        self.parser.error(n.token, &format!("nothing defines: {}", describe(kind, &name, &n.preps, types)), &hint)
    }

    // ---- Expressions ----

    /// Leaves the left value in rax and the right value in rcx.
    fn pair(&mut self, n: &Node) -> (String, String) {
        let left = self.expression(&n.kids[0]);
        let right = self.second(&n.kids[1]);
        (left, right)
    }
    /// Keeps rax and loads another value into rcx.
    fn second(&mut self, n: &Node) -> String {
        if n.kind == "number" {
            self.load_number(n.name().parse().unwrap(), 1);
            return "Number".into();
        }
        if simple(n) {
            let (typ, offset, global, _) = self.variable(n);
            if global {
                self.rip(&[0x48, 0x8B, 0x0D], Target::Global, offset as usize);
            } else {
                self.local(&[0x48, 0x8B, 0x8D], offset);
            }
            return typ;
        }
        self.push();
        let typ = self.expression(n);
        self.bytes(&[0x48, 0x89, 0xC1, 0x58]);
        typ
    }

    /// Emits code for an expression and returns its type.
    fn expression(&mut self, n: &Node) -> String {
        match n.kind {
            "number" => {
                self.number(n.name().parse().unwrap());
                "Number".into()
            }
            "truth" => {
                self.number((n.text == b"true") as i64);
                "Truth".into()
            }
            "text" => {
                self.literal(&n.text);
                "Text".into()
            }
            "program" => {
                self.number(0);
                "Program".into()
            }
            "variable" => {
                let (typ, offset, global, _) = self.variable(n);
                if global {
                    self.rip(&[0x48, 0x8B, 0x05], Target::Global, offset as usize);
                } else {
                    self.local(&[0x48, 0x8B, 0x85], offset);
                }
                typ
            }
            "not" => {
                self.want(&n.kids[0], "Truth", "the condition after 'not'");
                self.bytes(&[0x48, 0x83, 0xF0, 0x01]);
                "Truth".into()
            }
            "and" | "or" => {
                self.want(&n.kids[0], "Truth", "a condition");
                self.bytes(&[0x48, 0x85, 0xC0]);
                let end = self.jump(&[0x0F, if n.kind == "and" { 0x84 } else { 0x85 }]);
                self.want(&n.kids[1], "Truth", "a condition");
                self.land(end);
                "Truth".into()
            }
            "math" => self.math(n),
            "compare" => self.compare(n),
            "join" => {
                for k in &n.kids {
                    let typ = self.expression(k);
                    self.push();
                    if typ == "Number" || typ == "Truth" {
                        let f = self.find("noun", "text", &[], &[typ]).unwrap();
                        self.call(f, 1);
                        self.push();
                    } else if typ != "Text" {
                        self.parser.error(k.token, &format!("a {} cannot be joined to text", typ), "join Text, Number or Truth values");
                    }
                }
                let f = self.runtime("raw-followed");
                self.call(f, 2);
                "Text".into()
            }
            "noun" => self.noun(n),
            "adjective" => {
                let mut types = vec![self.expression(&n.kids[0])];
                if n.text == b"empty" && map_types(&types[0]).is_some() {
                    self.bytes(&[0x48, 0x8B, 0x00, 0x48, 0x83, 0x38, 0x00, 0x0F, 0x94, 0xC0, 0x0F, 0xB6, 0xC0]);
                    return "Truth".into();
                }
                if n.text == b"empty" && element(&types[0]).is_some() {
                    self.bytes(&[0x48, 0x83, 0x38, 0x00, 0x0F, 0x94, 0xC0, 0x0F, 0xB6, 0xC0]);
                    return "Truth".into();
                }
                self.push();
                for k in &n.kids[1..] {
                    types.push(self.expression(k));
                    self.push();
                }
                if n.text == b"containing" && types.len() == 2 && n.preps.is_empty() {
                    if let Some((key, _)) = map_types(&types[0]) {
                        self.must(n.kids[1].token, &types[1], key, "the key");
                        self.call_runtime("raw-holding", 2);
                        return "Truth".into();
                    }
                    if let Some(item) = element(&types[0]) {
                        self.must(n.kids[1].token, &types[1], item, "the item");
                        self.number((item == "Text") as i64);
                        self.push();
                        self.call_runtime("raw-presence", 3);
                        return "Truth".into();
                    }
                }
                self.resolve("adjective", n, &types)
            }
            "list" => {
                let typ = n.name();
                for k in &n.kids {
                    self.want(k, element(&typ).unwrap(), "each item");
                    self.push();
                }
                self.number(n.kids.len() as i64);
                self.push();
                let f = self.runtime("raw-list");
                self.call(f, 1);
                if !n.kids.is_empty() {
                    self.bytes(&[0x48, 0x8B, 0x48, 0x10]);
                    for i in (0..n.kids.len()).rev() {
                        self.bytes(&[0x5A, 0x48, 0x89, 0x91]);
                        self.int(i as i32 * 8);
                    }
                    self.bytes(&[0x48, 0xC7, 0x00]);
                    self.int(n.kids.len() as i32);
                }
                typ
            }
            "filter" => self.filter(n),
            "map" => {
                let typ = n.name();
                self.number((map_types(&typ).unwrap().0 == "Text") as i64);
                self.push();
                self.call_runtime("raw-map", 1);
                typ
            }
            "create" => {
                let typ = n.name();
                let mut offsets = vec![];
                for k in &n.kids {
                    let (offset, field) = self.field(&typ, &k.name()).unwrap();
                    self.want(&k.kids[0], &field, &format!("'{}'", k.name()));
                    self.push();
                    offsets.push(offset);
                }
                self.number(offsets.len() as i64 * 8);
                self.push();
                let f = self.runtime("raw-memory");
                self.call(f, 1);
                for offset in offsets.iter().rev() {
                    self.bytes(&[0x59, 0x48, 0x89, 0x88]);
                    self.int(*offset);
                }
                typ
            }
            "windows" => {
                self.windows(n);
                "Number".into()
            }
            _ => unreachable!(),
        }
    }

    fn math(&mut self, n: &Node) -> String {
        let (left, right) = self.pair(n);
        for (typ, k) in [(&left, &n.kids[0]), (&right, &n.kids[1])] {
            if typ == "Text" && n.text == b"plus" {
                self.parser.error(k.token, "'plus' adds numbers, but this is a Text", "write 'followed by' to join text");
            }
            self.must(k.token, typ, "Number", &format!("each side of '{}'", n.name()));
        }
        match n.text.as_slice() {
            b"plus" => self.bytes(&[0x48, 0x01, 0xC8]),
            b"minus" => self.bytes(&[0x48, 0x29, 0xC8]),
            b"times" => self.bytes(&[0x48, 0x0F, 0xAF, 0xC1]),
            _ => {
                self.bytes(&[0x48, 0x85, 0xC9, 0x75, 0x0D]);
                self.trap("raw-divides", n.token);
                // Dividing the lowest Number by -1 would crash the processor.
                self.bytes(&[0x48, 0x83, 0xF9, 0xFF]);
                if n.text == b"divided" {
                    self.bytes(&[0x75, 0x12, 0x48, 0xF7, 0xD8, 0x71, 0x12]);
                    self.trap("raw-overflows", n.token);
                    self.bytes(&[0x48, 0x99, 0x48, 0xF7, 0xF9]);
                } else {
                    self.bytes(&[0x75, 0x04, 0x31, 0xD2, 0xEB, 0x05, 0x48, 0x99, 0x48, 0xF7, 0xF9, 0x48, 0x89, 0xD0]);
                }
                return "Number".into();
            }
        }
        self.bytes(&[0x71, 0x0D]);
        self.trap("raw-overflows", n.token);
        "Number".into()
    }

    fn compare(&mut self, n: &Node) -> String {
        let (left, right) = self.pair(n);
        let set = match n.text.as_slice() {
            b"greater" => 0x9F,
            b"less" => 0x9C,
            b"least" => 0x9D,
            b"most" => 0x9E,
            _ => 0x94,
        };
        if set == 0x94 {
            self.must(n.kids[1].token, &right, &left, "the other side of 'is'");
            if left == "Text" {
                self.bytes(&[0x50, 0x51]);
                let f = self.runtime("raw-sameness");
                self.call(f, 2);
                return "Truth".into();
            }
        } else {
            for (typ, k) in [(&left, &n.kids[0]), (&right, &n.kids[1])] {
                if typ == "Text" {
                    self.parser.error(k.token, "only numbers can be greater or less", "for text, write: the order of first and second is less than 0");
                }
                self.must(k.token, typ, "Number", "each side of the comparison");
            }
        }
        self.bytes(&[0x48, 0x39, 0xC8, 0x0F, set, 0xC0, 0x0F, 0xB6, 0xC0]);
        "Truth".into()
    }

    fn noun(&mut self, n: &Node) -> String {
        let name = n.name();
        if name == "embedding" {
            if n.kids[0].kind != "text" {
                self.parser.error(n.token, "an embedding needs a file name in quotation marks", "for example: the embedding of \"help.txt\"");
            }
            let path = self.parser.beside(&self.parser.tokens[n.token].file, &n.kids[0].name());
            match std::fs::read(&path) {
                Ok(data) => self.literal(&data),
                Err(_) => self.parser.error(n.token, &format!("cannot read the file \"{}\"", path), "the path is relative to this source file"),
            }
            return "Text".into();
        }
        let owner = self.expression(&n.kids[0]);
        let item = element(&owner).map(|s| s.to_string());
        if n.preps == ["at"] && ((name == "item" && item.is_some()) || (name == "byte" && owner == "Text")) {
            let typ = self.second(&n.kids[1]);
            self.must(n.kids[1].token, &typ, "Number", "a position");
            self.bytes(&[0x48, 0x91]);
            self.check_position(n.token);
            if let Some(item) = item {
                self.bytes(&[0x48, 0x8B, 0x49, 0x10, 0x48, 0x8B, 0x04, 0xC1]);
                return item;
            }
            self.bytes(&[0x0F, 0xB6, 0x44, 0x01, 0x08]);
            return "Number".into();
        }
        if name == "length" && n.preps.is_empty() && (item.is_some() || owner == "Text") {
            self.bytes(&[0x48, 0x8B, 0x00]);
            return "Number".into();
        }
        if let Some((key, _)) = map_types(&owner).filter(|_| n.preps.is_empty()) {
            if name == "length" {
                self.bytes(&[0x48, 0x8B, 0x00, 0x48, 0x8B, 0x00]);
                return "Number".into();
            }
            if name == "keys" {
                self.push();
                self.call_runtime("raw-keys", 1);
                return format!("List of {}", key);
            }
        }
        match name.as_str() {
            "raw-word" => {
                self.bytes(&[0x48, 0x8B, 0x00]);
                return "Number".into();
            }
            "raw-byte" => {
                self.bytes(&[0x0F, 0xB6, 0x00]);
                return "Number".into();
            }
            "raw-frame" => {
                self.bytes(&[0x48, 0x89, 0xE8]);
                return "Number".into();
            }
            "raw-globals" => {
                self.rip(&[0x48, 0x8D, 0x05], Target::Global, 0);
                return "Number".into();
            }
            "raw-global-count" => {
                self.number(self.parser.globals.len() as i64);
                return "Number".into();
            }
            "raw-address" => return "Number".into(),
            "raw-text" => return "Text".into(),
            _ => {}
        }
        if let Some((offset, typ)) = self.field(&owner, &name).filter(|_| n.preps.is_empty()) {
            self.bytes(&[0x48, 0x8B, 0x80]);
            self.int(offset);
            return typ;
        }
        self.push();
        let mut types = vec![owner];
        for k in &n.kids[1..] {
            types.push(self.expression(k));
            self.push();
        }
        if name == "value" && n.preps == ["in"] {
            if let Some((key, value)) = map_types(&types[1]) {
                self.must(n.kids[0].token, &types[0], key, "the key");
                self.place(n.token);
                self.push();
                self.call_runtime("raw-fetch", 3);
                return value.into();
            }
        }
        self.resolve("noun", n, &types)
    }

    /// Calls a Windows function with the Microsoft x64 calling convention.
    fn windows(&mut self, n: &Node) {
        let count = n.kids.len();
        for k in &n.kids {
            self.want(k, "Number", "a Windows argument");
            self.push();
        }
        let name = n.name();
        let import = self.imports.iter().position(|i| *i == name).unwrap_or_else(|| {
            self.imports.push(name);
            self.imports.len() - 1
        });
        let extra = count.saturating_sub(4);
        self.bytes(&[0x48, 0x89, 0xE3, 0x48, 0x81, 0xEC]);
        self.int(32 + 8 * extra as i32);
        self.bytes(&[0x48, 0x83, 0xE4, 0xF0]);
        for i in 0..count {
            let from = 8 * (count - 1 - i) as i32;
            match i {
                0 => self.bytes(&[0x48, 0x8B, 0x8B]),
                1 => self.bytes(&[0x48, 0x8B, 0x93]),
                2 => self.bytes(&[0x4C, 0x8B, 0x83]),
                3 => self.bytes(&[0x4C, 0x8B, 0x8B]),
                _ => self.bytes(&[0x48, 0x8B, 0x83]),
            }
            self.int(from);
            if i > 3 {
                self.bytes(&[0x48, 0x89, 0x84, 0x24]);
                self.int(8 * i as i32);
            }
        }
        self.rip(&[0xFF, 0x15], Target::Import, import);
        self.bytes(&[0x48, 0x89, 0xDC, 0x48, 0x81, 0xC4]);
        self.int(8 * count as i32);
    }
}

fn describe(kind: &str, name: &str, preps: &[String], types: &[String]) -> String {
    let subject = if types[0] == "Program" { "the program".to_string() } else { types[0].clone() };
    let mut s = match kind {
        "noun" => format!("the {} of {}", name, subject),
        "adjective" => format!("{} is {}", subject, name),
        _ => format!("{} {}", subject, name),
    };
    let mut next = 1;
    if types.len() - 1 > preps.len() {
        s = format!("{} {}", s, types[1]);
        next = 2;
    }
    for (p, t) in preps.iter().zip(&types[next..]) {
        s = format!("{} {} {}", s, p, t);
    }
    s
}

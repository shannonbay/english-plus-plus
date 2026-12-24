//! The first English++ compiler. It exists to compile the one in ../compiler,
//! which is written in English++ and must produce exactly the same bytes.

mod emitter;
mod image;
mod lexer;
mod parser;

pub const RUNTIME_NAME: &str = "the runtime";

pub fn fail_at(file: &str, line: usize, message: &str, hint: &str) -> ! {
    eprintln!("{}:{}: error: {}\n  hint: {}", file, line, message, hint);
    std::process::exit(1)
}

fn fail(message: &str) -> ! {
    eprintln!("{}", message);
    std::process::exit(1)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || args.len() > 2 {
        fail("usage: epp program.epp [program.exe]");
    }
    let source = &args[0];
    let stem = match source.strip_suffix(".epp") {
        Some(s) => s,
        None => fail("error: the source file must end in .epp"),
    };
    let target = args.get(1).cloned().unwrap_or_else(|| format!("{}.exe", stem));
    let text = std::fs::read(source).unwrap_or_else(|_| fail(&format!("error: cannot read the file \"{}\"", source)));

    let mut parser = parser::Parser::new();
    parser.load(RUNTIME_NAME, include_bytes!("../../compiler/runtime.epp"));
    parser.runtime_globals = parser.globals.len();
    parser.runtime_signatures = parser.signatures.len();
    parser.load(source, &text);
    let mut emitter = emitter::Emitter::new(parser);
    emitter.program();
    let image = image::build(emitter);
    if std::fs::write(&target, image).is_err() {
        fail(&format!("error: cannot write the file \"{}\"", target));
    }
}

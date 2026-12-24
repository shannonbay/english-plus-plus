//! Runs every program through both compilers: this one, and the one in English++.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::OnceLock;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn run(program: &str, args: &[&str], input: &str) -> Output {
    let mut child = Command::new(program)
        .args(args)
        .current_dir(root())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // A program that never reads its input may end first, which is fine.
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    child.wait_with_output().unwrap()
}

const RUST: &str = env!("CARGO_BIN_EXE_epp");

/// The English++ compiler, compiled by the Rust compiler.
fn native() -> &'static str {
    static PATH: OnceLock<String> = OnceLock::new();
    PATH.get_or_init(|| {
        std::fs::create_dir_all(root().join("build")).unwrap();
        let path = root().join("build/test-epp.exe").display().to_string();
        let out = run(RUST, &["compiler/epp.epp", &path], "");
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        path
    })
}

/// Compiles with both compilers, and insists that they agree on every byte.
fn compile(source: &str, name: &str) -> Result<String, String> {
    let paths = ["rust", "native"].map(|k| root().join(format!("build/test-{}-{}.exe", name, k)).display().to_string());
    let outs = [run(RUST, &[source, &paths[0]], ""), run(native(), &[source, &paths[1]], "")];
    let errors = outs.each_ref().map(|o| String::from_utf8_lossy(&o.stderr).into_owned());
    assert_eq!(errors[0], errors[1], "the compilers disagree about {}", source);
    assert_eq!(outs[0].status.code(), outs[1].status.code(), "{}", source);
    if !outs[0].status.success() {
        return Err(errors[0].clone());
    }
    assert!(std::fs::read(&paths[0]).unwrap() == std::fs::read(&paths[1]).unwrap(), "different output for {}", source);
    Ok(paths[1].clone())
}

fn cases(folder: &str) -> Vec<(String, String, String)> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(root().join(folder)).unwrap().map(|f| f.unwrap().path()).collect();
    files.sort();
    assert!(!files.is_empty());
    files
        .iter()
        .map(|f| {
            let name = f.file_stem().unwrap().to_str().unwrap().to_string();
            let text = std::fs::read_to_string(f).unwrap();
            let expect = text.lines().find_map(|l| l.strip_prefix("Note: expect: ")).unwrap().to_string();
            (format!("{}/{}.epp", folder, name), name, expect)
        })
        .collect()
}

/// Runs a check on every item, a few at a time. Antivirus programs scan each new
/// executable, which takes longer than compiling it.
fn each<T: Sync>(items: &[T], check: impl Fn(&T) + Sync) {
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                while let Some(item) = items.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                    check(item);
                }
            });
        }
    });
}

#[test]
fn compiles_itself() {
    let second = compile("compiler/epp.epp", "self").unwrap();
    let third = root().join("build/test-self-third.exe").display().to_string();
    assert!(run(&second, &["compiler/epp.epp", &third], "").status.success());
    assert!(std::fs::read(second).unwrap() == std::fs::read(third).unwrap());
}

#[test]
fn programs_print_what_is_expected() {
    let programs = [("tests/basics.epp", "basics", 7), ("tests/words.epp", "words", 0), ("tests/maps.epp", "maps", 0), ("tests/filters.epp", "filters", 0), ("tests/churn.epp", "churn", 0), ("examples/tour.epp", "tour", 0), ("examples/hello.epp", "hello", 0)];
    each(&programs, |&(source, name, code)| {
        let program = compile(source, name).unwrap();
        let out = run(&program, &["x", "y z", ""], "first\r\nabc\ndef");
        let expected = std::fs::read_to_string(root().join(format!("tests/{}.expected", name))).unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout), expected.replace("\r\n", "\n"), "{}", source);
        assert_eq!(out.status.code(), Some(code), "{}", source);
    });
}

#[test]
fn the_guide_shows_programs_that_work() {
    let read = |path: String| std::fs::read_to_string(root().join(path)).unwrap().replace("\r\n", "\n");
    let guide = read("docs/LANGUAGE.md".into());
    let mut count = 0;
    for file in std::fs::read_dir(root().join("examples/guide")).unwrap() {
        let path = file.unwrap().path();
        if path.extension().map_or(true, |e| e != "epp") {
            continue;
        }
        let name = path.file_stem().unwrap().to_str().unwrap();
        let source = format!("examples/guide/{}.epp", name);
        assert!(guide.contains(&read(source.clone())), "docs/LANGUAGE.md must show {} as it is", source);
        let program = compile(&source, &format!("guide-{}", name)).unwrap();
        let out = run(&program, &[], &read(format!("tests/guide/{}.in", name)));
        assert_eq!(String::from_utf8_lossy(&out.stdout), read(format!("tests/guide/{}.expected", name)), "{}", source);
        count += 1;
    }
    assert!(count > 0);
}

#[test]
fn mistakes_are_explained() {
    each(&cases("tests/errors"), |(source, name, expect)| {
        let error = compile(source, &format!("error-{}", name)).expect_err(source);
        assert!(error.contains(expect.as_str()), "{}: {}", source, error);
    });
}

#[test]
fn failures_are_explained() {
    each(&cases("tests/failures"), |(source, name, expect)| {
        let program = compile(source, &format!("failure-{}", name)).unwrap();
        let out = run(&program, &[], "");
        let error = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(1), "{}", source);
        assert!(error.contains(expect.as_str()), "{}: {}", source, error);
    });
}

//! Lays out a Windows executable (PE32+) without a linker.

use crate::emitter::{Emitter, Target};

const PAGE: usize = 4096;
const FILE: usize = 512;

fn round(n: usize, to: usize) -> usize {
    (n + to - 1) / to * to
}

struct Bytes(Vec<u8>);

impl Bytes {
    fn put(&mut self, value: usize, size: usize) {
        let end = self.0.len() + size;
        self.0.extend_from_slice(&value.to_le_bytes()[..size.min(8)]);
        self.0.resize(end, 0);
    }
    fn fill(&mut self, to: usize) {
        self.0.resize(to, 0);
    }
}

pub fn build(mut e: Emitter) -> Vec<u8> {
    let text = PAGE;
    let rdata = text + round(e.code.len(), PAGE);

    // Imports: directory, lookup table, address table, names, then the literals.
    let table = (e.imports.len() + 1) * 8;
    let addresses = rdata + 40 + table;
    let names = addresses + table;
    let mut entries = vec![];
    let mut name_bytes = Bytes(vec![]);
    for i in &e.imports {
        entries.push(names + name_bytes.0.len());
        name_bytes.put(0, 2);
        name_bytes.0.extend_from_slice(i.as_bytes());
        name_bytes.put(0, 1);
        if name_bytes.0.len() % 2 != 0 {
            name_bytes.put(0, 1);
        }
    }
    let library = names + name_bytes.0.len();
    name_bytes.0.extend_from_slice(b"kernel32.dll\0");
    let size = name_bytes.0.len();
    name_bytes.fill(round(size, 8));
    let literals = names + name_bytes.0.len();

    let mut data = Bytes(vec![]);
    data.put(rdata + 40, 4);
    data.put(0, 8);
    data.put(library, 4);
    data.put(addresses, 4);
    data.put(0, 8);
    data.put(0, 8);
    data.put(0, 4);
    for _ in 0..2 {
        for x in &entries {
            data.put(*x, 8);
        }
        data.put(0, 8);
    }
    data.0.extend_from_slice(&name_bytes.0);
    data.0.extend_from_slice(&e.literals);

    let bss = rdata + round(data.0.len(), PAGE);
    let bss_size = e.global_types.len() * 8 + 8;

    for f in &e.fixups {
        let target = match f.target {
            Target::Function => text + e.starts[f.value],
            Target::Literal => literals + f.value,
            Target::Global => bss + f.value,
            Target::Import => addresses + f.value * 8,
        };
        let distance = target as i64 - (text + f.at + 4) as i64;
        e.code[f.at..f.at + 4].copy_from_slice(&(distance as i32).to_le_bytes());
    }

    let text_file = round(e.code.len(), FILE);
    let data_file = round(data.0.len(), FILE);
    let mut out = Bytes(vec![]);
    out.0.extend_from_slice(b"MZ");
    out.fill(60);
    out.put(64, 4);
    out.0.extend_from_slice(b"PE\0\0");
    out.put(0x8664, 2); // x86-64
    out.put(3, 2); // sections
    out.put(0, 12); // no timestamp, so builds are reproducible
    out.put(240, 2);
    out.put(0x22, 2); // executable, large addresses
    out.put(0x20B, 2);
    out.put(1, 2); // linker version
    out.put(text_file, 4);
    out.put(data_file, 4);
    out.put(bss_size, 4);
    out.put(text, 4); // entry point
    out.put(text, 4);
    out.put(0x1_4000_0000, 8);
    out.put(PAGE, 4);
    out.put(FILE, 4);
    out.put(6, 2); // Windows version
    out.put(0, 2);
    out.put(0, 4);
    out.put(6, 2);
    out.put(0, 2);
    out.put(0, 4);
    out.put(bss + round(bss_size, PAGE), 4);
    out.put(FILE, 4); // headers
    out.put(0, 4);
    out.put(3, 2); // console
    out.put(0x8160, 2); // random base, no executable data
    out.put(0x1000_0000, 8); // stack: 256 MB reserved
    out.put(0x1_0000, 8);
    out.put(0x10_0000, 8);
    out.put(0x1000, 8);
    out.put(0, 4);
    out.put(16, 4);
    for i in 0..16 {
        let (at, size) = match i {
            1 => (rdata, 40),
            12 => (addresses, table),
            _ => (0, 0),
        };
        out.put(at, 4);
        out.put(size, 4);
    }
    let sections: [(&[u8; 8], usize, usize, usize, usize, usize); 3] = [
        (b".text\0\0\0", e.code.len(), text, text_file, FILE, 0x6000_0020),
        (b".rdata\0\0", data.0.len(), rdata, data_file, FILE + text_file, 0x4000_0040),
        (b".data\0\0\0", bss_size, bss, 0, 0, 0xC000_0080),
    ];
    for (name, size, at, file_size, file_at, flags) in sections {
        out.0.extend_from_slice(name);
        out.put(size, 4);
        out.put(at, 4);
        out.put(file_size, 4);
        out.put(file_at, 4);
        out.put(0, 8);
        out.put(0, 4);
        out.put(flags, 4);
    }
    out.fill(FILE);
    out.0.extend_from_slice(&e.code);
    out.fill(FILE + text_file);
    out.0.extend_from_slice(&data.0);
    out.fill(FILE + text_file + data_file);
    out.0
}

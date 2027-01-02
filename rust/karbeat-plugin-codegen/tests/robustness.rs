//! Packages come from strangers: no source may crash the compiler, and anything it accepts
//! must be valid WebAssembly.
#![allow(clippy::unwrap_used, reason = "tests fail by panicking")]

use fastrand::Rng;
use karbeat_plugin_codegen::{MemoryLimits, generate};
use karbeat_plugin_ir::{Keyword, compile};
use wasmparser::validate;

const SOURCES: [&str; 3] = [
    include_str!("fixtures/delay.dgir"),
    include_str!("fixtures/delay_simd.dgir"),
    "import daw.now(a: i64) -> f64
    const limit: u32 = 9
    export global level: f32 = 0.5

    fn helper(a: f32, flag: bool) -> f32:
        if flag:
            ret a
        else:
            b = clamp a, neg inf, 1.0
            ret b
        end_if
    end_fn

    export fn test(p: ptr, n: u32, wide: i64) -> f32:
        level = call helper(level, true)
        time = call daw.now(wide)
        bits: i64 = bitcast time
        bits = rotl bits, 3
        small: u32 = cast bits
        v: v4f32 = vload p, 0
        loop outer: i in 0..n step 4:
            loop inner: j in i..limit:
                br_if gt j, small, outer
                w = vsplat level
                m = vlt v, w
                v = vselect m, v, w
                x = vextract v, 3
                store p, j, x
            end_loop
            q = addr p, i, v4f32
            copy q, p, 16
        end_loop
        vstore p, 4, v align 8
        x: f32 = cast time
        less = lt x, level
        x = select less, x, level
        ret x
    end_fn",
];

/// Words that replace others, next to the keywords.
const EXTRAS: [&str; 12] = [
    "0",
    "1",
    "-1",
    "2147483647",
    "0.5",
    "..",
    "(",
    ")",
    ":",
    "\n",
    "p",
    "i",
];

fn mutate(source: &str, random: &mut Rng) -> String {
    // Newlines are kept as words, because they end statements.
    let spaced = source
        .lines()
        .map(|line| line.split(';').next().unwrap_or(line))
        .collect::<Vec<_>>()
        .join(" \n ");
    let mut words: Vec<&str> = spaced.split(' ').filter(|word| !word.is_empty()).collect();

    for _ in 0..random.usize(1..4) {
        let (first, second) = (random.usize(..words.len()), random.usize(..words.len()));
        match random.u8(..5) {
            0 => {
                words.remove(first);
            }
            1 => words.swap(first, second),
            2 => words
                .splice(first..=first, [*random.choice(EXTRAS.iter()).unwrap()])
                .for_each(drop),
            3 => {
                let keyword = random.choice(Keyword::ALL).unwrap();
                words
                    .splice(first..=first, [keyword.as_str()])
                    .for_each(drop);
            }
            _ => {
                let copied = words.get(second).copied().unwrap_or("");
                words.insert(first, copied);
            }
        }
    }
    words.join(" ")
}

#[test]
fn damaged_sources_are_rejected_or_compile_to_valid_modules() {
    let mut random = Rng::with_seed(7);
    let mut accepted = 0;

    for round in 0..30_000_usize {
        let source = SOURCES.iter().cycle().nth(round % SOURCES.len()).unwrap();
        let damaged = mutate(source, &mut random);

        if let Ok(module) = compile(&damaged) {
            let wasm = generate(&module, MemoryLimits::fixed(1024)).unwrap();
            assert!(validate(&wasm).is_ok(), "invalid module from:\n{damaged}");
            accepted += 1;
        }
    }

    // Otherwise the test would say nothing about the generator.
    assert!(accepted > 500, "only {accepted} sources were accepted");
}

// Additive in-process libFuzzer harness for elfcat.
//
// elfcat is a binary-only crate (no lib.rs), so we pull its modules into this
// fuzz crate verbatim via #[path] includes and drive the SAME code its main()
// runs: ParsedElf::from_bytes -> construct_filename -> generate_report. We feed
// the fuzzer bytes straight into the parser (no disk I/O) and discard the HTML
// report String, so nothing is written to the read-only image dir (SPEC item 13).
// Upstream source is untouched; this crate only CALLS it.
#![no_main]

#[path = "../../../src/elf/mod.rs"]
mod elf;
#[path = "../../../src/report_gen.rs"]
mod report_gen;
#[path = "../../../src/utils.rs"]
mod utils;

use elf::parser::ParsedElf;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    // A fixed, in-CWD-relative name; from_bytes only uses it for the report title,
    // and construct_filename derives an output name from it. No file is opened.
    let filename = "fuzz-input";

    let elf = match ParsedElf::from_bytes(filename, data) {
        Ok(e) => e,
        Err(_) => return,
    };

    // Exercise the same filename-construction path main() uses.
    let _ = utils::construct_filename(filename);

    // Generate the full HTML report (the heavy, bug-prone code path) and drop it.
    let _report = report_gen::generate_report(&elf);
});

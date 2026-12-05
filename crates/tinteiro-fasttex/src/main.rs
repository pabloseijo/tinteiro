use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("Usage: tinteiro-fasttex <input.tex> [-o <output.pdf>]");
        process::exit(2);
    }
    let input = PathBuf::from(&args[0]);
    let output = if args.len() >= 3 && args[1] == "-o" {
        PathBuf::from(&args[2])
    } else {
        input.with_extension("pdf")
    };

    let source = fs::read_to_string(&input).unwrap_or_else(|err| {
        eprintln!("Failed to read {}: {err}", input.display());
        process::exit(1);
    });
    let compiled = tinteiro_fasttex::compile_to_pdf(&source, input.parent());
    if let Err(err) = fs::write(&output, &compiled.pdf) {
        eprintln!("Failed to write {}: {err}", output.display());
        process::exit(1);
    }
    println!(
        "Compiled {} -> {} ({} pages in {:.2} ms)",
        input.display(),
        output.display(),
        compiled.pages,
        compiled.elapsed_us as f64 / 1000.0
    );
}

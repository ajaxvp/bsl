mod preprocess;
mod lex;
mod parse;
mod analyze;
mod reduce;

use std::{fs::OpenOptions, io::Write, os::unix::fs::OpenOptionsExt};

use clap::Parser;

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    /// Destination of output binary
    #[arg(short, default_value_t = String::from("a.out"))]
    output: String,

    /// Display symbol table
    #[arg(long, default_value_t = false)]
    symbols: bool,

    /// Source file
    file: String,
}

fn main() {
    let cli = Cli::parse();
    let Ok(content) = std::fs::read_to_string(&cli.file) else {
        eprintln!("error: could not open the file '{}' for reading", cli.file);
        return;
    };
    let preprocessed = match preprocess::preprocess(content) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("error: failed during preprocessing: {}", e.message());
            return;
        }
    };
    // eprintln!("{}", preprocessed);
    let tokens = match lex::lex(preprocessed) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("error: {}", e.message());
            return;
        }
    };
    // eprintln!("{:?}", tokens);
    let mut program = match parse::parse(tokens) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("error: {}", e.message());
            return;
        }
    };
    let analysis = match analyze::analyze(&mut program) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("error: {}", e.message());
            return;
        }
    };
    let program = program;
    // eprintln!("{:?}", program);
    // eprintln!("{:?}", analysis);
    let bytes = match reduce::reduce(program, analysis) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("error: {}", e.message());
            return;
        }
    };
    // eprintln!("{:?}", bytes);
    let Ok(mut file) = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o755)
        .open(cli.output) else {
        eprintln!("error: could not open the output file for writing");
        return;
    };
    let Ok(_) = file.write_all(&bytes) else {
        eprintln!("error: failed to write binary to destination");
        return;
    };
}

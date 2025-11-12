use clap::Parser;
use std::io::BufReader;
use std::fs::File;
use std::io::BufRead;
use anyhow::{Context, Result};

/// Search for a pattern in a file and display the lines that contain it.
#[derive(Parser)]
struct Cli {
    /// The pattern to look for
    pattern: String,
    /// The path to the file to read
    path: std::path::PathBuf,
}

#[derive(Debug)]
struct CustomError(String);

fn main() -> Result<()> {
    let args = Cli::parse();
    //let content = std::fs::read_to_string(&args.path).expect("could not read file");
    let f = File::open(&args.path).with_context(|| format!("could not read file `{:?}`", &args.path))?;

    let reader = BufReader::new(f);

    for line_result in reader.lines() {
        let line = line_result.expect("couldn't read line");
        if line.contains(&args.pattern) {
            println!("{}", line);
        }
    }
    Ok(())
    //let mut line = String::new();
    //let len = reader.read_line(&mut line)?;    
    /*
    for line in content.lines() {
        if line.contains(&args.pattern) {
            println!("{}", line);
        }
    }*/
    //println!("pattern: {:?}, path: {:?}", args.pattern, args.path)
}

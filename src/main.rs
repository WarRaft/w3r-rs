//! `w3r-rs`: checks region files, lists their regions, and converts them
//! to text and back. See `usage`.

use std::process::ExitCode;

use w3r_rs::{parse, text};

fn usage() {
    eprintln!("usage: w3r-rs <war3map.w3r>                         check: read and write back");
    eprintln!("       w3r-rs --list <war3map.w3r>                  the regions, tab-separated");
    eprintln!("       w3r-rs --text <war3map.w3r>                  the text form, to stdout");
    eprintln!("       w3r-rs --from-text <in.ini> <war3map.w3r>    the text form back to a file");
}

fn read(path: &str) -> Result<(Vec<u8>, w3r_rs::Regions), String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    let file = parse(&bytes).map_err(|e| format!("{path}: {e}"))?;
    Ok((bytes, file))
}

fn run(args: &[&str]) -> Result<(), String> {
    match args {
        ["--list", path] => {
            let (_, file) = read(path)?;
            println!("name\tindex\tleft\tbottom\tright\ttop\tweather\tsound\tcolor");
            for r in &file.regions {
                println!(
                    "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{},{},{},{}",
                    r.name, r.index, r.left, r.bottom, r.right, r.top, r.weather, r.sound, r.red,
                    r.green, r.blue, r.alpha
                );
            }
            Ok(())
        }
        ["--text", path] => {
            let (_, file) = read(path)?;
            print!("{}", text::to_text(&file).map_err(|e| format!("{path}: {e}"))?);
            Ok(())
        }
        ["--from-text", input, output] => {
            let src = std::fs::read_to_string(input).map_err(|e| format!("{input}: {e}"))?;
            let parsed = text::from_text(&src);
            let Some(file) = parsed.file else {
                let lines: Vec<String> = parsed
                    .errors
                    .iter()
                    .map(|e| format!("{input}:{}:{}: {}", e.line, e.col, e.message))
                    .collect();
                return Err(lines.join("\n"));
            };
            let bytes = file.to_bytes().map_err(|e| format!("{input}: {e}"))?;
            std::fs::write(output, bytes).map_err(|e| format!("{output}: {e}"))
        }
        [path] if !path.starts_with('-') => {
            let (bytes, file) = read(path)?;
            if file.to_bytes().ok() != Some(bytes) {
                return Err(format!("{path}: differs after writing"));
            }
            println!("{path}: {} regions", file.regions.len());
            Ok(())
        }
        _ => {
            usage();
            Err(String::new())
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            if !e.is_empty() {
                eprintln!("{e}");
            }
            ExitCode::FAILURE
        }
    }
}

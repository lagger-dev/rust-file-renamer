use clap::Parser;
use std::fs;
use std::path::Path;

#[derive(Parser)]
#[command(name = "rust-file-renamer")]
struct Args {
    #[arg(default_value = ".")]
    folder: String,
    #[arg(short, long, default_value = "file-")]
    prefix: String,
}
fn main() {
    let args = Args::parse();
    let path = Path::new(&args.folder);
    let mut files: Vec<_> = fs::read_dir(path)
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_file())
        .map(|e| e.path())
        .collect();
    files.sort();
    for (i, file) in files.iter().enumerate() {
        let ext = file.extension().and_then(|e| e.to_str()).unwrap_or("");
        let new_name = if ext.is_empty() {
            format!("{}{:03}", args.prefix, i + 1)
        } else {
            format!("{}{:03}.{}", args.prefix, i + 1, ext)
        };
        fs::rename(file, path.join(new_name)).unwrap_or_else(|e| eprintln!("{}", e));
    }
}

use clap::Parser;
use std::fs::OpenOptions;
use std::path::PathBuf;

/// Shrink or extend the size of a file to the specified size
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// The target size in bytes
    #[arg(short, long)]
    size: u64,

    /// The path to the file you want to truncate
    file: PathBuf,
}

fn main() {
    // Parse command-line arguments
    let args = Args::parse();

    // The standard Unix truncate command creates the file if it doesn't exist.
    // We replicate that behavior using OpenOptions.
    let file = match OpenOptions::new()
        .write(true)
        .create(true)
        .open(&args.file)
    {
        Ok(f) => f,
        Err(e) => {
            eprintln!("Error: Failed to open or create '{}': {}", args.file.display(), e);
            std::process::exit(1);
        }
    };

    // Apply the new length to the file
    if let Err(e) = file.set_len(args.size) {
        eprintln!("Error: Failed to truncate file: {}", e);
        std::process::exit(1);
    }

    println!("Successfully truncated '{}' to {} bytes.", args.file.display(), args.size);
}
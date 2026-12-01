mod loader;
mod memory;
mod decoder;

use clap::Parser;
use std::path::PathBuf;

#[derive(Parser)]
#[command(version, about = "Run a ToyMachine executable")]
struct Cli {
    /// Path to the ToyMachine executable.
    #[arg(value_name = "FILE")]
    path: PathBuf,
}

fn main() -> Result<(), loader::LoadError> {
    let cli = Cli::parse();
    let mut memory = memory::Memory::new(0, 0, 0, 0);

    loader::load_executable(&mut memory, cli.path.as_path())?;

    let word = memory.fetch_instruction(0x0004).expect("fetch failed");
    let instruction = decoder::decode(word).expect("decode failed");
    instruction.dump();

    Ok(())
}
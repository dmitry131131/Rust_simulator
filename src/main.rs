mod loader;
mod memory;
mod decoder;
mod core;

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
    let mut memory = Box::new(memory::Memory::new(0, 0, 0, 0));

    loader::load_executable(&mut memory, cli.path.as_path())?;
    let mut core = core::Core::new(memory);

    while core.step().expect("Execution error!") == core::StepOutcome::Continue {}
    core.dump().expect("Dump error!");

    Ok(())
}
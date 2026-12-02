use clap::error::Result;

use crate::memory::{CODE_START, Memory};

#[derive(Debug)]
pub(crate) enum ExecutionError {
    
}

pub(crate) struct Core {
    pc: usize,
    registers: [u16; 16],
    memory: Box<Memory>,
}

impl Core {
    pub(crate) fn new(memory: Box<Memory>) -> Self {
         Self {
             pc: CODE_START,
             registers: [0; 16],
             memory,
         }
    }

    pub(crate) fn step() -> Result<(), ExecutionError> {
        Ok(())
    }

    // Dumps registerts state
    pub(crate) fn dump(&self) -> Result<(), ExecutionError> {
        eprintln!("pc = 0x{:X}", self.pc);
        
        for i in 0..self.registers.len(){
            eprintln!("r{} = {}", i, self.registers[i]);
        }
        
        Ok(())
    }
}

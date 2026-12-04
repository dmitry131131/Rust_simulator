use self::StepOutcome::{Continue, Halted};
use crate::decoder::{Instruction, Opcode, decode};

use crate::memory::{self, CODE_START, Memory};

#[derive(Debug)]
pub(crate) enum ExecutionError {
    Fetch { pc: usize, source: memory::MemoryError },
    Decode { pc: usize, source: crate::decoder::DecodeError },
    DivisionByZero { pc: usize, opcode: Opcode },
    DataAccess { pc: usize, source: memory::MemoryError },
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum StepOutcome {
    Continue,
    Halted,
}

pub(crate) struct Core {
    pc: usize,
    // r0 allways 0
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

    pub(crate) fn step(&mut self) -> Result<StepOutcome, ExecutionError> {
        let word = self
            .memory
            .fetch_instruction(self.pc)
            .map_err(|err| ExecutionError::Fetch {
                pc: self.pc,
                source: err,
            })?;

        let instruction = decode(word).map_err(|err| ExecutionError::Decode {
            pc: self.pc,
            source: err,
        })?;

        self.execute(&instruction)
    }

    fn execute(&mut self, instr: &Instruction) -> Result<StepOutcome, ExecutionError> {
        let pc = self.pc;
        let next_pc = pc + size_of::<u32>();
        let rs1 = self.registers[usize::from(instr.rs1)];
        let rs2 = self.registers[usize::from(instr.rs2)];
        let rhs = rs2 | instr.imm;

        let data_address = || usize::from(rs1.wrapping_add(rs2).wrapping_add(instr.imm));
        let data_error = |source| ExecutionError::DataAccess { pc, source };

        let value = match instr.opcode {
            Opcode::Add => rs1.wrapping_add(rhs),
            Opcode::Sub => rs1.wrapping_sub(rhs),
            Opcode::Mul => rs1.wrapping_mul(rhs),
            
            Opcode::Modu => rs1
                .checked_rem(rhs)
                .ok_or_else(|| ExecutionError::DivisionByZero {
                    pc,
                    opcode: instr.opcode,
                })?,
            
            Opcode::Div => i32::from(rs1 as i16)
                .checked_div(i32::from(rhs as i16))
                .ok_or_else(|| ExecutionError::DivisionByZero {
                    pc,
                    opcode: instr.opcode,
                })? as u16,
            
            Opcode::Divu => rs1
                .checked_div(rhs)
                .ok_or_else(|| ExecutionError::DivisionByZero {
                    pc,
                    opcode: instr.opcode,
                })?,
            
            Opcode::OrNot => rs1 | !rhs,
            Opcode::And => rs1 & rhs,
            Opcode::Lsl => rs1 << (rhs & 0xF),
            Opcode::Lsr => rs1 >> (rhs & 0xF),
            Opcode::Asr => ((rs1 as i16) >> (rhs & 0xF)) as u16,
            
            Opcode::Cmp => u16::from(!Self::compare(rs1, rs2, instr.imm)),
            
            Opcode::Brn => return Ok(self.branch(instr, next_pc)),
            Opcode::Ld => self.memory.read_u16(data_address()).map_err(data_error)?,
            
            Opcode::St => {
                let value = self.registers[usize::from(instr.rd)];
                self.memory
                    .write_u16(data_address(), value)
                    .map_err(data_error)?;
                
                value
            }
        };

        self.write_register(instr.rd, value);
        self.pc = next_pc;
        Ok(Continue)
    }

    fn write_register(&mut self, register: u8, value: u16) {
        if register != 0 {
            self.registers[usize::from(register)] = value;
        }
    }

    fn compare(rs1: u16, rs2: u16, code: u16) -> bool {
        match code {
            0x0 => rs1 == rs2,
            0x1 => rs1 != rs2,
            0x2 => rs1 & rs2 == 0,
            0x3 => rs1 & rs2 != 0,
            0x4 => (rs1 as i16) < (rs2 as i16),
            0x5 => (rs1 as i16) > (rs2 as i16),
            0x6 => (rs1 as i16) >= (rs2 as i16),
            0x7 => (rs1 as i16) <= (rs2 as i16),
            0x8 => rs1 < rs2,
            0x9 => rs1 > rs2,
            0xA => rs1 <= rs2,
            0xB => rs1 >= rs2,
            _ => unreachable!("decode validates comparison codes"),
        }
    }

    fn branch(&mut self, instr: &Instruction, next_pc: usize) -> StepOutcome {
        // The instruction writes its link register before testing the branch.
        self.write_register(instr.rd, next_pc as u16);
        if self.registers[usize::from(instr.rs1)] != 0 {
            self.pc = next_pc;
            return Continue;
        }

        let target = self.registers[usize::from(instr.rs2)] | instr.imm;
        if target & 0b11 != 0 {
            return Halted;
        }

        self.pc = usize::from(target);
        Continue
    }

    pub(crate) fn get_pc(&self) -> usize {
        self.pc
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

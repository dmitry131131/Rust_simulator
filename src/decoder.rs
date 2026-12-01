use clap::error::Result;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DecodeError {
    InvalidInstruction { instr: u32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Opcode {
    Add,
    Sub,
    Mul,
    Modu,
    Div,
    Divu,
    OrNot,
    And,
    Lsl,
    Lsr,
    Asr,
    Cmp,
    Brn,
    Ld,
    St,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Instruction {
    pub(crate) opcode: Opcode,
    pub(crate) rd: u8,
    pub(crate) rs1: u8,
    pub(crate) rs2: u8,
    pub(crate) imm: u16,
}

impl Instruction {
    pub(crate) fn dump(&self) {
        let mnemonic = format!("{:?}", self.opcode).to_ascii_uppercase();
        eprintln!(
            "{mnemonic} r{}, r{}, r{}, 0x{:04X}",
            self.rd, self.rs1, self.rs2, self.imm
        );
    }
}

pub(crate) fn decode(instr: u32) -> Result<Instruction, DecodeError> {
    let opcode = match (instr >> 28) as u8 {
        0x0 => Opcode::Add,
        0x1 => Opcode::Sub,
        0x2 => Opcode::Mul,
        0x3 => Opcode::Modu,
        0x4 => Opcode::Div,
        0x5 => Opcode::Divu,
        0x6 => Opcode::OrNot,
        0x7 => Opcode::And,
        0x8 => Opcode::Lsl,
        0x9 => Opcode::Lsr,
        0xA => Opcode::Asr,
        0xB => Opcode::Cmp,
        0xC => Opcode::Brn,
        0xD => Opcode::Ld,
        0xE => Opcode::St,
        _ => return Err(DecodeError::InvalidInstruction { instr }),
    };

    let rd = ((instr >> 24) & 0xF) as u8;
    let rs1 = ((instr >> 20) & 0xF) as u8;
    let rs2 = ((instr >> 16) & 0xF) as u8;
    let imm = (instr & 0xFFFF) as u16;

    if opcode == Opcode::Cmp && imm > 0xB {
        return Err(DecodeError::InvalidInstruction { instr });
    }

    Ok(Instruction { opcode, rd, rs1, rs2, imm })
}

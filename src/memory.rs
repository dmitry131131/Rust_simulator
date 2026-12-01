pub(crate) const CODE_START: usize = 0x0004;
pub(crate) const PERIPHERAL_START: usize = 0xF000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AccessKind {
    Read,
    Write,
    Execute,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum MemoryError {
    OutOfBounds { address: usize, len: usize },
    AccessDenied { address: usize, access: AccessKind },
    MisalignedInstruction { address: usize },
    PeripheralNotImplemented { address: usize },
    SectionOverflow { address: usize, len: usize, section_end: usize },
}

pub(crate) struct Memory {
    data: [u8; 64 * 1024],
    cdata_addr: u32,
    smc_addr: u32,
    data_addr: u32,
    heap_addr: u32
}

impl Memory {
    pub(crate) fn new(cdata_addr: u32, smc_addr: u32, data_addr: u32, heap_addr: u32) -> Self {
        Self {
            data: [0; 64 * 1024],
            cdata_addr: cdata_addr,
            smc_addr: smc_addr,
            data_addr: data_addr,
            heap_addr: heap_addr,
        }
    }

    fn check_bounds(&self, address: usize, len: usize, access: AccessKind) -> Result<usize, MemoryError> {
        let end = address
            .checked_add(len)
            .filter(|&end| end <= self.data.len())
            .ok_or(MemoryError::OutOfBounds { address, len })?;

        if address < CODE_START {
            return Err(MemoryError::AccessDenied { address, access });
        }
        if end > PERIPHERAL_START {
            return Err(MemoryError::PeripheralNotImplemented {
                address: address.max(PERIPHERAL_START),
            });
        }

        Ok(end)
    }

    fn next_section_start(&self, address: usize) -> usize {
        [
            self.cdata_addr as usize,
            self.smc_addr as usize,
            self.data_addr as usize,
            self.heap_addr as usize,
            PERIPHERAL_START,
        ]
        .into_iter()
        .filter(|&start| start > address)
        .min()
        .unwrap_or(PERIPHERAL_START)
    }

    pub(crate) fn fetch_instruction(&self, address: usize) -> Result<u32, MemoryError> {
        if address % 4 != 0 {
            return Err(MemoryError::MisalignedInstruction { address });
        }

        let end = self.check_bounds(address, size_of::<u32>(), AccessKind::Execute)?;
        let code_end = self.next_section_start(CODE_START - 1);
        let smc_start = self.smc_addr as usize;
        let in_code = end <= code_end;
        let in_smc = smc_start != 0
            && address >= smc_start
            && end <= self.next_section_start(smc_start);
        
        if !in_code && !in_smc {
            return Err(MemoryError::AccessDenied {
                address,
                access: AccessKind::Execute,
            });
        }

        let slice = &self.data[address..end];
        let bytes: [u8; size_of::<u32>()] = slice
            .try_into()
            .map_err(|_| MemoryError::OutOfBounds { address, len: size_of::<u32>() })?;
        
        Ok(u32::from_be_bytes(bytes))
    }

    pub fn read_u16(&self, address: usize) -> Result<u16, MemoryError> {
        let end = self.check_bounds(address, size_of::<u16>(), AccessKind::Read)?;
        let slice = &self.data[address..end];
        let bytes: [u8; size_of::<u16>()] = slice
            .try_into()
            .map_err(|_| MemoryError::OutOfBounds { address, len: size_of::<u16>() })?;
        
        Ok(u16::from_be_bytes(bytes))
    }

    pub(crate) fn write_u16(&mut self, address: usize, value: u16) -> Result<(), MemoryError> {
        let end = self.check_bounds(address, size_of::<u16>(), AccessKind::Write)?;
        // The first section after CDATA is writable. Zero addresses mark absent sections.
        let write_start = self.next_section_start(self.cdata_addr as usize);
        if address < write_start {
            return Err(MemoryError::AccessDenied {
                address,
                access: AccessKind::Write,
            });
        }

        self.data[address..end].copy_from_slice(&value.to_be_bytes());
        Ok(())
    }

    pub(crate) fn load_section(&mut self, address: usize, bytes: &[u8]) -> Result<(), MemoryError> {
        let len = bytes.len();
        let end = self.check_bounds(address, len, AccessKind::Write)?;
        let section_end = self.next_section_start(address);
        if end > section_end {
            return Err(MemoryError::SectionOverflow { address, len, section_end });
        }

        self.data[address..end].copy_from_slice(bytes);
        Ok(())
    }
}
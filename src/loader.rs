use crate::memory::{self, CODE_START, PERIPHERAL_START};
use std::{fs, path::Path};

const MAGIC: &[u8; 4] = b"Toy1";
const HEADER_LEN: usize = 20;

#[derive(Debug)]
pub(crate) enum LoadError {
    Io(std::io::Error),
    TruncatedFile { expected: usize, actual: usize },
    InvalidSignature { found: [u8; 4] },
    InvalidCodeSize { size: u16 },
    TrailingBytes { expected: usize, actual: usize },
    InvalidSectionAddress { section: &'static str, address: usize },
    InvalidSectionOrder { section: &'static str, address: usize, previous: usize },
    MissingSection { section: &'static str },
    Memory { section: &'static str, source: memory::MemoryError },
}

#[derive(Debug, Clone, Copy)]
struct Header {
    code_sz: u16,
    cdata: u16,     // may 0
    cdata_sz: u16,  // may 0
    smc: u16,       // may 0
    data: u16,      // may 0
    data_sz: u16,   // may 0
    mem: u16,       // may 0
    dbg_sz: u16,    // may 0
}

fn load_header(bytes: &[u8]) -> Result<Header, LoadError> {
    let raw = bytes.get(0..HEADER_LEN).ok_or(LoadError::TruncatedFile {
        expected: HEADER_LEN,
        actual: bytes.len(),
    })?;

    // Check magic
    let found = [raw[0], raw[1], raw[2], raw[3]];
    if &found != MAGIC {
        return Err(LoadError::InvalidSignature { found });
    }

    let read_u16 = |offset: usize| u16::from_be_bytes([raw[offset], raw[offset + 1]]);

    let code_sz = read_u16(4);
    if code_sz == 0 || code_sz % 4 != 0 {
        return Err(LoadError::InvalidCodeSize { size: code_sz });
    }

    Ok(Header {
        code_sz,
        cdata: read_u16(6),
        cdata_sz: read_u16(8),
        smc: read_u16(10),
        data: read_u16(12),
        data_sz: read_u16(14),
        mem: read_u16(16),
        dbg_sz: read_u16(18),
    })
}

pub(crate) fn load_executable(memory: &mut memory::Memory, path: &Path) -> Result<(), LoadError> {
    let bytes = fs::read(path).map_err(LoadError::Io)?;
    let header = load_header(&bytes)?;

    let code_end = HEADER_LEN + usize::from(header.code_sz);
    let cdata_end = code_end + usize::from(header.cdata_sz);
    let data_end = cdata_end + usize::from(header.data_sz);
    let expected = data_end + usize::from(header.dbg_sz);
    let actual = bytes.len();
    if actual < expected {
        return Err(LoadError::TruncatedFile { expected, actual });
    }
    if actual > expected {
        return Err(LoadError::TrailingBytes { expected, actual });
    }

    let mut previous = CODE_START;
    for (section, address) in [
        ("CDATA", header.cdata),
        ("SMC", header.smc),
        ("DATA", header.data),
        ("MEM", header.mem),
    ] {
        let address = usize::from(address);
        if address == 0 {
            continue;
        }
        if !(CODE_START..PERIPHERAL_START).contains(&address) {
            return Err(LoadError::InvalidSectionAddress { section, address });
        }
        if address <= previous {
            return Err(LoadError::InvalidSectionOrder { section, address, previous });
        }
        previous = address;
    }

    // SMC and MEM start zeroed
    let mut loaded = memory::Memory::new(
        u32::from(header.cdata),
        u32::from(header.smc),
        u32::from(header.data),
        u32::from(header.mem),
    );
    for (section, address, contents) in [
        ("CODE", CODE_START, &bytes[HEADER_LEN..code_end]),
        ("CDATA", usize::from(header.cdata), &bytes[code_end..cdata_end]),
        ("DATA", usize::from(header.data), &bytes[cdata_end..data_end]),
    ] {
        if contents.is_empty() {
            continue;
        }
        if address == 0 {
            return Err(LoadError::MissingSection { section });
        }
        loaded
            .load_section(address, contents)
            .map_err(|source| LoadError::Memory { section, source })?;
    }

    *memory = loaded;
    Ok(())
}

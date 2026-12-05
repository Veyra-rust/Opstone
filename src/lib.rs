#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]
use std::{error::Error, fmt, iter::FusedIterator};

pub mod aarch64;
pub mod arm;
pub mod assembly;
pub mod bpf;
pub mod evm;
pub mod m68k;
pub mod m680x;
pub mod mips;
pub mod mos65xx;
pub mod powerpc;
pub mod riscv;
pub mod sh;
pub mod sparc;
pub mod systemz;
mod tablegen;
pub mod tms320c64x;
pub mod wasm;
pub mod tricore;
pub mod x86;
pub mod xcore;
pub use aarch64::{AArch64, Instruction};
pub use arm::Arm;
pub use x86::X86;

/// Byte order of the encoded instruction stream.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Endian {
    #[default]
    Little,
    Big,
}

/// Read and write roles of a structured operand.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Access(pub u8);
impl Access {
    pub const READ: Self = Self(1);
    pub const WRITE: Self = Self(2);
    pub const READ_WRITE: Self = Self(3);
    pub fn reads(self) -> bool {
        self.0 & 1 != 0
    }
    pub fn writes(self) -> bool {
        self.0 & 2 != 0
    }
}

/// Control flow after an instruction completes.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Flow {
    #[default]
    Next,
    Jump,
    Conditional,
    Call,
    Return,
    Stop,
}

/// State carried between consecutive instructions, including Thumb IT/VPT predicates.
/// Thumb drops pending predicates after an address discontinuity. A fresh state
/// also starts an independent stream at an otherwise contiguous address.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct StreamState {
    pub(crate) thumb_it: u8,
    pub(crate) thumb_vpt: u16,
    pub(crate) thumb_next: Option<u64>,
}

impl StreamState {
    /// The 5.0.9 C iterator carries pending Thumb predicates on its handle
    /// across caller-selected addresses. Its bulk decoder resets the handle
    /// at the start of each call.
    #[cfg(feature = "capstone5")]
    #[doc(hidden)]
    pub fn continue_capstone5_at(&mut self, address: u64) {
        if self.thumb_next.is_some() {
            self.thumb_next = Some(address);
        }
    }

    /// Advance over a soft-failed Thumb instruction while preserving pending
    /// predicate slots. This supports consumers whose reference accepts such
    /// instructions without consuming a slot. A discontinuous address leaves
    /// the state untouched.
    pub fn advance_soft_failed(&mut self, from: u64, size: usize) {
        if self.thumb_next == Some(from) {
            self.thumb_next = Some(from.wrapping_add(size as u64));
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DecodeError {
    Truncated {
        address: u64,
        needed: usize,
        available: usize,
    },
    Invalid {
        address: u64,
    },
    /// The encoding was recognized, but the backend lacks a lowering for it.
    Unsupported {
        address: u64,
        opcode: &'static str,
    },
}
impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Truncated {
                address,
                needed,
                available,
            } => write!(
                f,
                "truncated instruction at {address:#x} ({available} of {needed} bytes)"
            ),
            Self::Invalid { address } => write!(f, "invalid encoding at {address:#x}"),
            Self::Unsupported { address, opcode } => {
                write!(f, "unsupported {opcode} at {address:#x}")
            }
        }
    }
}
impl Error for DecodeError {}
pub trait InstructionSize {
    fn size(&self) -> usize;
}
pub trait Backend {
    type Record: InstructionSize;
    fn decode_one(&self, bytes: &[u8], address: u64) -> Result<Self::Record, DecodeError>;
    /// Decode the next instruction in a sequential stream. For stateful
    /// instruction sets, the caller can save and restore this state at known boundaries.
    fn decode_next(
        &self,
        bytes: &[u8],
        address: u64,
        _state: &mut StreamState,
    ) -> Result<Self::Record, DecodeError> {
        self.decode_one(bytes, address)
    }
    fn instructions<'a>(&'a self, bytes: &'a [u8], address: u64) -> Instructions<'a, Self>
    where
        Self: Sized,
    {
        Instructions {
            backend: self,
            bytes,
            address,
            state: StreamState::default(),
        }
    }
}
/// Emits one error at the failing address, then stops. An empty slice ends
/// normally. Virtual addresses wrap modulo 2^64.
pub struct Instructions<'a, B> {
    backend: &'a B,
    bytes: &'a [u8],
    address: u64,
    state: StreamState,
}
impl<B: Backend> Iterator for Instructions<'_, B> {
    type Item = Result<B::Record, DecodeError>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.bytes.is_empty() {
            return None;
        }
        let result = self
            .backend
            .decode_next(self.bytes, self.address, &mut self.state);
        match &result {
            Ok(insn) if (1..=self.bytes.len()).contains(&insn.size()) => {
                self.bytes = &self.bytes[insn.size()..];
                self.address = self.address.wrapping_add(insn.size() as u64);
            }
            Ok(_) => {
                self.bytes = &[];
                return Some(Err(DecodeError::Invalid {
                    address: self.address,
                }));
            }
            Err(_) => self.bytes = &[],
        }
        Some(result)
    }
}
impl<B: Backend> FusedIterator for Instructions<'_, B> {}

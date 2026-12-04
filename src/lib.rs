#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]
use std::{error::Error, fmt, iter::FusedIterator};

pub mod aarch64;
pub use aarch64::{AArch64, Instruction};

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
    fn instructions<'a>(&'a self, bytes: &'a [u8], address: u64) -> Instructions<'a, Self>
    where
        Self: Sized,
    {
        Instructions {
            backend: self,
            bytes,
            address,
        }
    }
}
/// Emits one error at the failing address, then stops. An empty slice ends
/// normally. Virtual addresses wrap modulo 2^64.
pub struct Instructions<'a, B> {
    backend: &'a B,
    bytes: &'a [u8],
    address: u64,
}
impl<B: Backend> Iterator for Instructions<'_, B> {
    type Item = Result<B::Record, DecodeError>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.bytes.is_empty() {
            return None;
        }
        let result = self.backend.decode_one(self.bytes, self.address);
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

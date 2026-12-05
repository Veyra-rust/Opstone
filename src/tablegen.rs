//! Interpreter for the LLVM disassembler bytecode shared by the native instruction backends.
//! Tables and jump destinations are validated during generation.
pub(crate) mod legacy;

struct Cursor<'a> {
    code: &'a [u8],
    pos: usize,
}

impl Cursor<'_> {
    fn byte(&mut self) -> u32 {
        let value = self.code[self.pos];
        self.pos += 1;
        u32::from(value)
    }

    fn uleb(&mut self) -> u64 {
        let mut result = 0;
        let mut shift = 0;
        loop {
            let byte = self.byte();
            result |= u64::from(byte & 0x7f) << shift;
            if byte < 0x80 {
                return result;
            }
            shift += 7;
        }
    }

    fn skip_if(&mut self, condition: bool) {
        let offset = self.byte() | (self.byte() << 8) | (self.byte() << 16);
        if condition {
            self.pos += offset as usize;
        }
    }

    fn extract(&mut self, word: u64) -> u64 {
        let offset = self.byte();
        let width = self.byte();
        (word >> offset) & (u64::MAX >> (64 - width))
    }
}

pub(crate) fn traverse<T>(
    table: &[u8],
    word: u32,
    feature: impl Fn(u32) -> bool,
    operands: impl Fn(u16, usize, bool) -> Option<T>,
) -> Option<T> {
    traverse_reserved_bits(table, word, feature, |op, recipe, bits| {
        operands(op, recipe, bits != 0)
    })
}

/// Reports bits that deviate from this decoder leaf's SoftFail masks.
/// Callers that lower equivalent encodings may use this to recover the
/// specified values of reserved fields after identifying the same opcode.
pub(crate) fn traverse_reserved_bits<T>(
    table: &[u8],
    word: u32,
    feature: impl Fn(u32) -> bool,
    operands: impl Fn(u16, usize, u32) -> Option<T>,
) -> Option<T> {
    traverse_wide(table, u64::from(word), feature, |op, recipe, bits| {
        operands(op, recipe, bits as u32)
    })
}

/// The longest instruction accepted by the pinned SystemZ backend contains 48 bits.
pub(crate) fn traverse_wide<T>(
    table: &[u8],
    word: u64,
    feature: impl Fn(u32) -> bool,
    operands: impl Fn(u16, usize, u64) -> Option<T>,
) -> Option<T> {
    let mut cursor = Cursor {
        code: table,
        pos: 0,
    };
    let mut field = 0;
    let mut soft_fail = 0;
    loop {
        match cursor.byte() {
            1 => field = cursor.extract(word),
            2 => {
                let expected = cursor.uleb();
                cursor.skip_if(expected != field);
            }
            3 => {
                let observed = cursor.extract(word);
                let expected = cursor.uleb();
                cursor.skip_if(observed != expected);
            }
            4 => {
                let predicate = cursor.uleb();
                cursor.skip_if(!feature(predicate as u32));
            }
            op @ (5 | 6) => {
                let opcode = cursor.uleb() as u16;
                let recipe = cursor.uleb() as usize;
                let result = operands(opcode, recipe, soft_fail);
                if op == 5 || result.is_some() {
                    return result;
                }
                cursor.skip_if(true);
                soft_fail = 0;
            }
            7 => {
                let positive = cursor.uleb();
                let negative = cursor.uleb();
                soft_fail |= (word & positive) | (!word & negative);
            }
            8 => return None,
            _ => unreachable!("invalid generated decoder operation"),
        }
    }
}

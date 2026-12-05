// Probe the pinned reference decoder's actual LLVM opcode and consumed length.
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>

// The internal reference header expects bool to have been declared.
#include "arch/X86/X86DisassemblerDecoder.h"

static int get_byte(const struct reader_info *r, uint8_t *v, uint64_t address) {
  if (address >= r->size)
    return -1;
  *v = r->code[address];
  return 0;
}
int main(void) {
  uint8_t row[17];
  while (fread(row, 1, sizeof row, stdin) == sizeof row) {
    struct InternalInstruction i = {0};
    struct reader_info r = {row + 2, row[1], 0};
    DisassemblerMode mode = row[0] == 16   ? MODE_16BIT
                            : row[0] == 32 ? MODE_32BIT
                                           : MODE_64BIT;
    uint16_t uid =
        decodeInstruction(&i, get_byte, &r, 0, mode) ? 0 : i.instructionID;
    putchar(uid & 255);
    putchar(uid >> 8);
    putchar(uid ? (int)i.length : 0);
    putchar(i.modRMOffset);
    putchar(i.displacementOffset);
    putchar(i.immediateOffset);
    putchar(i.consumedSIB);
  }
  return ferror(stdin) || ferror(stdout);
}

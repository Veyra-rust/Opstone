// Public structured records, including failed access queries for the released
// backend.
#include <capstone/capstone.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static void record(csh h, const cs_insn *i) {
  printf("%u|%u|%" PRIx64 "|%s|%s|", i->id, i->size, i->address, i->mnemonic,
         i->op_str);
  for (unsigned j = 0; j < i->size; j++)
    printf("%02x", i->bytes[j]);
  if (!i->id)
    return;
  const cs_detail *d = i->detail;
  const char *name = cs_insn_name(h, i->id);
  printf("|%s|", name ? name : "");
  for (unsigned j = 0; j < d->groups_count; ++j)
    printf("%u=%s,", d->groups[j], cs_group_name(h, d->groups[j]));
  putchar('|');
  for (unsigned j = 0; j < d->regs_read_count; ++j)
    printf("%u,", d->regs_read[j]);
  putchar('|');
  for (unsigned j = 0; j < d->regs_write_count; ++j)
    printf("%u,", d->regs_write[j]);
  cs_regs read, write;
  uint8_t nr = 0, nw = 0;
  const cs_err access = cs_regs_access(h, i, read, &nr, write, &nw);
  printf("|%u:%u|", access, cs_errno(h));
  for (unsigned j = 0; j < d->mips.op_count; ++j) {
    const cs_mips_op *op = &d->mips.operands[j];
    printf("%u:", op->type);
    switch (op->type) {
    case MIPS_OP_REG:
      printf("%u=%s", op->reg, cs_reg_name(h, op->reg));
      break;
    case MIPS_OP_IMM:
      printf("%" PRId64, op->imm);
      break;
    case MIPS_OP_MEM:
      printf("%u:%" PRId64, op->mem.base, op->mem.disp);
      break;
    default:
      exit(EXIT_FAILURE);
    }
    putchar(',');
  }
  putchar('|');
  for (unsigned t = MIPS_OP_REG; t <= MIPS_OP_MEM; t++) {
    int n = cs_op_count(h, i, t);
    if (n > 0)
      printf("%u:%d:%d,", t, n, cs_op_index(h, i, t, n));
  }
}
#include "stream_corpus.h"
int main(void) {
  for (uint32_t bits = 0; bits < 64; ++bits) {
    for (unsigned order = 0; order < 2; ++order) {
      cs_mode requested = (bits << 2) | (order ? CS_MODE_BIG_ENDIAN : 0);
      csh h = 0;
      if (cs_open(CS_ARCH_MIPS, requested | CS_MODE_16, &h) != CS_ERR_MODE ||
          cs_open(CS_ARCH_MIPS, requested, &h) != CS_ERR_OK)
        return EXIT_FAILURE;
      if (cs_option(h, CS_OPT_SYNTAX, CS_OPT_SYNTAX_DEFAULT) != CS_ERR_OPTION ||
          cs_option(h, CS_OPT_MODE, requested | CS_MODE_16) != CS_ERR_OPTION ||
          cs_option(h, CS_OPT_MODE, CS_MODE_MIPS32R6) != CS_ERR_OK)
        return EXIT_FAILURE;
      uint8_t mult[] = {0x18, 0x00, 0x64, 0x00};
      cs_insn *out = NULL;
      if (cs_disasm(h, mult, sizeof(mult), 0, 1, &out) != 1 ||
          out->id != MIPS_INS_MULT || strcmp(out->op_str, "$v1, $a0"))
        return EXIT_FAILURE;
      cs_free(out, 1);
      cs_close(&h);
    }
  }
  const cs_mode mode[] = {4,  0x80000004, 8,  0x80000008, 20,  0x80000014,
                          64, 0x80000040, 72, 0x80000048, 132, 0x80000084,
                          36, 0x80000024, 0,  68};
  return run_stream_corpus(CS_ARCH_MIPS, mode, sizeof(mode) / sizeof(mode[0]),
                           record);
}

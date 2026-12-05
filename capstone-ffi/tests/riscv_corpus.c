// Public structured records, including failed access queries for the released
// backend.
#include <capstone/capstone.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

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
  printf("|%u:%u|%u|", access, cs_errno(h), d->riscv.need_effective_addr);
  for (unsigned j = 0; j < d->riscv.op_count; ++j) {
    const cs_riscv_op *op = &d->riscv.operands[j];
    printf("%u:", op->type);
    switch (op->type) {
    case RISCV_OP_REG:
      printf("%u=%s", op->reg, cs_reg_name(h, op->reg));
      break;
    case RISCV_OP_IMM:
      printf("%" PRId64, op->imm);
      break;
    case RISCV_OP_MEM:
      printf("%u:%" PRId64, op->mem.base, op->mem.disp);
      break;
    default:
      exit(EXIT_FAILURE);
    }
    putchar(',');
  }
  putchar('|');
  for (unsigned t = RISCV_OP_REG; t <= RISCV_OP_MEM; t++) {
    int n = cs_op_count(h, i, t);
    if (n > 0)
      printf("%u:%d:%d,", t, n, cs_op_index(h, i, t, n));
  }
}
#include "stream_corpus.h"
int main(void) {
  const cs_mode modes[] = {0, 1, 2, 3, 4, 5, 6, 7};
  for (size_t n = 0; n < 8; n++) {
    csh h = 0;
    if (cs_open(CS_ARCH_RISCV, modes[n] | CS_MODE_BIG_ENDIAN, &h) !=
            CS_ERR_MODE ||
        cs_open(CS_ARCH_RISCV, modes[n], &h) != CS_ERR_OK)
      return EXIT_FAILURE;
    if (cs_option(h, CS_OPT_MODE, CS_MODE_BIG_ENDIAN) != CS_ERR_OPTION ||
        cs_option(h, CS_OPT_MODE, (n ^ 4)) != CS_ERR_OK ||
        cs_option(h, CS_OPT_SYNTAX, CS_OPT_SYNTAX_NOREGNAME) != CS_ERR_OK)
      return EXIT_FAILURE;
    // The released option callback ignores valid changes to the mode.
    uint8_t compressed_nop[] = {1, 0};
    cs_insn *out = NULL;
    size_t count = cs_disasm(h, compressed_nop, 2, 0, 1, &out);
    if (count != ((n & 4) != 0))
      return EXIT_FAILURE;
    if (count)
      cs_free(out, count);
    cs_close(&h);
  }
  return run_stream_corpus(CS_ARCH_RISCV, modes, 8, record);
}

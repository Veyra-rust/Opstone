// Public ABI observations from one C client linked separately to each implementation.
#include <capstone/capstone.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

static void record(csh h, const cs_insn *i) {
  printf("%u|%u|%" PRIx64 "|%s|%s|", i->id, i->size, i->address, i->mnemonic,
         i->op_str);
  for (unsigned j = 0; j < i->size; ++j)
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
  const cs_err err = cs_regs_access(h, i, read, &nr, write, &nw);
  printf("|%u:%u|", err, cs_errno(h));
  for (unsigned j = 0; j < d->xcore.op_count; ++j) {
    const cs_xcore_op *op = &d->xcore.operands[j];
    printf("%u:", op->type);
    switch (op->type) {
    case XCORE_OP_REG: printf("%u=%s", op->reg, cs_reg_name(h, op->reg)); break;
    case XCORE_OP_IMM: printf("%d", op->imm); break;
    case XCORE_OP_MEM:
      printf("%u:%u:%d:%d", op->mem.base, op->mem.index, op->mem.disp, op->mem.direct);
      break;
    default: break;
    }
    putchar(',');
  }
  putchar('|');
  for (unsigned t = XCORE_OP_REG; t <= XCORE_OP_MEM; ++t) {
    int n = cs_op_count(h, i, t);
    if (n > 0)
      printf("%u:%d:%d,", t, n, cs_op_index(h, i, t, n));
  }
}
#include "stream_corpus.h"

int main(void) {
  const cs_mode modes[] = {0, CS_MODE_BIG_ENDIAN};
  csh h = 0;
  if (cs_open(CS_ARCH_XCORE, CS_MODE_32, &h) != CS_ERR_MODE ||
      cs_open(CS_ARCH_XCORE, modes[0], &h) != CS_ERR_OK ||
      cs_option(h, CS_OPT_SYNTAX, CS_OPT_SYNTAX_NOREGNAME) != CS_ERR_OK ||
      cs_option(h, CS_OPT_MODE, CS_MODE_BIG_ENDIAN) != CS_ERR_OK ||
      cs_option(h, CS_OPT_MODE, CS_MODE_32) != CS_ERR_OPTION)
    return EXIT_FAILURE;
  cs_close(&h);
  return run_stream_corpus(CS_ARCH_XCORE, modes, 2, record);
}

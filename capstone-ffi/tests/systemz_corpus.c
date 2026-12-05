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
  if (!i->id || !i->detail)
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
  printf("%u|", d->sysz.cc);
  for (unsigned j = 0; j < d->sysz.op_count; ++j) {
    const cs_sysz_op *op = &d->sysz.operands[j];
    printf("%u:", op->type);
    switch (op->type) {
    case SYSZ_OP_ACREG:
    case SYSZ_OP_REG: printf("%u=%s", op->reg, cs_reg_name(h, op->reg)); break;
    case SYSZ_OP_IMM: printf("%" PRId64, op->imm); break;
    case SYSZ_OP_MEM:
      printf("%u:%u:%" PRId64 ":%" PRIu64, op->mem.base, op->mem.index, op->mem.disp, op->mem.length);
      break;
    default: break;
    }
    putchar(',');
  }
  putchar('|');
  const unsigned types[] = {SYSZ_OP_REG, SYSZ_OP_IMM, SYSZ_OP_MEM, SYSZ_OP_ACREG};
  for (size_t k = 0; k < sizeof(types)/sizeof(types[0]); ++k) {
    unsigned t = types[k];
    int n = cs_op_count(h, i, t);
    if (n > 0)
      printf("%u:%d:%d,", t, n, cs_op_index(h, i, t, n));
  }
}
#include "stream_corpus.h"

int main(void) {
  const cs_mode modes[] = {0, CS_MODE_BIG_ENDIAN, 0, CS_MODE_BIG_ENDIAN, 0, CS_MODE_BIG_ENDIAN};
  csh h = 0;
  if (cs_open(CS_ARCH_SYSZ, CS_MODE_32, &h) != CS_ERR_MODE ||
      cs_open(CS_ARCH_SYSZ, modes[0], &h) != CS_ERR_OK ||
      cs_option(h, CS_OPT_SYNTAX, CS_OPT_SYNTAX_NOREGNAME) != CS_ERR_OK ||
      cs_option(h, CS_OPT_MODE, CS_MODE_BIG_ENDIAN) != CS_ERR_OK ||
      cs_option(h, CS_OPT_MODE, CS_MODE_32) != CS_ERR_OPTION)
    return EXIT_FAILURE;
  cs_close(&h);
  return run_stream_modes(CS_ARCH_SYSZ, modes, 6, 4, record);
}

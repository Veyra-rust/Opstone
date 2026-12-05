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
  printf("|%u:%u|%u|%u|%u|", access, cs_errno(h), d->ppc.bc, d->ppc.bh,
         d->ppc.update_cr0);
  for (unsigned j = 0; j < d->ppc.op_count; ++j) {
    const cs_ppc_op *op = &d->ppc.operands[j];
    printf("%u:", op->type);
    switch (op->type) {
    case PPC_OP_REG:
      printf("%u=%s", op->reg, cs_reg_name(h, op->reg));
      break;
    case PPC_OP_IMM:
      printf("%" PRId64, op->imm);
      break;
    case PPC_OP_MEM:
      printf("%u:%" PRId32, op->mem.base, op->mem.disp);
      break;
    default:
      exit(EXIT_FAILURE);
    }
    putchar(',');
  }
  putchar('|');
  for (unsigned t = PPC_OP_REG; t <= PPC_OP_MEM; t++) {
    int n = cs_op_count(h, i, t);
    if (n > 0)
      printf("%u:%d:%d,", t, n, cs_op_index(h, i, t, n));
  }
}
#include "stream_corpus.h"
int main(void) {
  cs_mode modes[12];
  const cs_mode config[] = {0,           CS_MODE_32, CS_MODE_64,
                            CS_MODE_QPX, CS_MODE_PS, CS_MODE_QPX | CS_MODE_PS};
  for (unsigned n = 0; n < 12; n++) {
    modes[n] = config[n / 2] | (n % 2 ? CS_MODE_BIG_ENDIAN : 0);
    csh h = 0;
    if (cs_open(CS_ARCH_PPC, modes[n] | CS_MODE_SPE, &h) != CS_ERR_MODE ||
        cs_open(CS_ARCH_PPC, modes[n] | CS_MODE_BOOKE, &h) != CS_ERR_MODE ||
        cs_open(CS_ARCH_PPC, modes[n], &h) != CS_ERR_OK ||
        cs_option(h, CS_OPT_MODE, CS_MODE_SPE) != CS_ERR_OPTION ||
        cs_option(h, CS_OPT_MODE, CS_MODE_BIG_ENDIAN) != CS_ERR_OK)
      return EXIT_FAILURE;
    const uint8_t code[] = {0x60, 0, 0, 0};
    cs_insn *out = NULL;
    if (cs_disasm(h, code, sizeof code, 0, 1, &out) != 1 ||
        out->id != PPC_INS_NOP)
      return EXIT_FAILURE;
    cs_free(out, 1);
    cs_close(&h);
  }
  return run_stream_corpus(CS_ARCH_PPC, modes, 12, record);
}

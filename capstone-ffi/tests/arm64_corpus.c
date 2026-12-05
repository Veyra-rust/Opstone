// Serialize every public ARM64 operand field and generic register-access list.
#include <capstone/capstone.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
static void regs(const uint16_t *r, unsigned n) {
  for (unsigned j = 0; j < n; ++j)
    printf("%u,", r[j]);
}
static void record(csh h, const cs_insn *i) {
  printf("%u|%u|%" PRIx64 "|%s|%s|", i->id, i->size, i->address, i->mnemonic,
         i->op_str);
  for (unsigned j = 0; j < i->size; j++)
    printf("%02x", i->bytes[j]);
  if (!i->id)
    return;
  const cs_detail *d = i->detail;
  const cs_arm64 *a = &d->arm64;
  putchar('|');
  for (unsigned j = 0; j < d->groups_count; j++)
    printf("%u,", d->groups[j]);
  putchar('|');
  regs(d->regs_read, d->regs_read_count);
  putchar('|');
  regs(d->regs_write, d->regs_write_count);
  uint16_t read[64], write[64];
  uint8_t nr = 0, nw = 0;
  cs_err error = cs_regs_access(h, i, read, &nr, write, &nw);
  printf("|%u|", error);
  regs(read, nr);
  putchar('|');
  regs(write, nw);
  printf("|%u|%u|%u|%u|%u|%u|", a->cc, a->update_flags, d->writeback, a->writeback,
         a->post_index, a->op_count);
  if (a->op_count > 8)
    exit(EXIT_FAILURE);
  for (unsigned n = 0; n < a->op_count; n++) {
    const cs_arm64_op *o = &a->operands[n];
    if (n)
      putchar('/');
    printf("%u:", o->type);
    switch (o->type) {
    case ARM64_OP_MEM:
      printf("%u,%u,%d", o->mem.base, o->mem.index, o->mem.disp);
      break;
    case ARM64_OP_SME_INDEX:
      printf("%u,%u,%d", o->sme_index.reg, o->sme_index.base,
             o->sme_index.disp);
      break;
    case ARM64_OP_FP:
      printf("%a", o->fp);
      break;
    case ARM64_OP_IMM:
    case ARM64_OP_CIMM:
      printf("%" PRId64, o->imm);
      break;
    case ARM64_OP_SVCR:
      printf("%u,%u", o->svcr, o->sys);
      break;
    default:
      printf("%u", o->reg);
      break;
    }
    printf(":%d:%u:%u:%u:%u:%u", o->vector_index, o->vas, o->shift.type,
           o->shift.value, o->ext, o->access);
  }
}
#include "stream_corpus.h"
int main(int argc, char **argv) {
  if (argc == 2 && strcmp(argv[1], "--names") == 0) {
    csh h;
    if (cs_open(CS_ARCH_ARM64, 0, &h) != CS_ERR_OK)
      return 1;
    for (unsigned id = 0; id <= ARM64_INS_ENDING; ++id) {
      const char *name = cs_insn_name(h, id);
      printf("%u %s\n", id, name ? name : "-");
    }
    return cs_close(&h) != CS_ERR_OK;
  }
  const cs_mode modes[] = {0, CS_MODE_BIG_ENDIAN, 0, CS_MODE_BIG_ENDIAN};
  return run_stream_corpus(CS_ARCH_ARM64, modes, 4, record);
}

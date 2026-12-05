// Stable public SuperH ABI observed through both allocation and iterator APIs.
#include <capstone/capstone.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

static void record(csh h, const cs_insn *i) {
  printf("%u|%u|%" PRIx64 "|%s|%s|", i->id, i->size, i->address, i->mnemonic,
         i->op_str);
  for (unsigned n = 0; n < i->size; n++)
    printf("%02x", i->bytes[n]);
  if (!i->id)
    return;
  const cs_detail *d = i->detail;
  const char *name = cs_insn_name(h, i->id);
  printf("|%s|", name ? name : "");
  for (unsigned n = 0; n < d->groups_count; n++) {
    const char *g = cs_group_name(h, d->groups[n]);
    printf("%u=%s,", d->groups[n], g ? g : "");
  }
  putchar('|');
  for (unsigned n = 0; n < d->regs_read_count; n++)
    printf("%u,", d->regs_read[n]);
  putchar('|');
  for (unsigned n = 0; n < d->regs_write_count; n++)
    printf("%u,", d->regs_write[n]);
  cs_regs read, write;
  uint8_t nr = 0, nw = 0;
  cs_err err = cs_regs_access(h, i, read, &nr, write, &nw);
  printf("|%u:%u:", err, cs_errno(h));
  for (unsigned n = 0; n < nr; n++)
    printf("%u,", read[n]);
  putchar(':');
  for (unsigned n = 0; n < nw; n++)
    printf("%u,", write[n]);
  printf("|%u:%u:%u|", d->sh.insn, d->sh.size, d->sh.op_count);
  for (unsigned n = 0; n < d->sh.op_count; n++) {
    const cs_sh_op *o = &d->sh.operands[n];
    printf("%u:", o->type);
    if (i->id == SH_INS_DSP) {
      printf("%u:%u:%u:%u:%u:%d:", o->dsp.insn, o->dsp.operand[0],
             o->dsp.operand[1], o->dsp.cc, o->dsp.imm, o->dsp.size);
      for (unsigned k = 0; k < 6; k++)
        printf("%u,", o->dsp.r[k]);
    } else if (o->type == SH_OP_REG)
      printf("%u=%s", o->reg, cs_reg_name(h, o->reg));
    else if (o->type == SH_OP_IMM)
      printf("%" PRIu64, o->imm);
    else if (o->type == SH_OP_MEM)
      printf("%u:%u:%u", o->mem.address, o->mem.reg, o->mem.disp);
    putchar('/');
  }
  putchar('|');
  for (unsigned k = 0; k <= 3; k++) {
    int n = cs_op_count(h, i, k);
    cs_err e = cs_errno(h);
    printf("%d:%u:%d,", n, e, cs_op_index(h, i, k, 1));
  }
}
#include "stream_corpus.h"
int main(void) {
  const cs_mode modes[] = {0,
                           2,
                           4,
                           8,
                           16,
                           32,
                           2 | 64,
                           4 | 64,
                           16 | 64,
                           32 | 64,
                           2 | 128,
                           8 | 128,
                           32 | 128,
                           32 | 64 | 128,
                           CS_MODE_BIG_ENDIAN,
                           CS_MODE_BIG_ENDIAN | 4,
                           CS_MODE_BIG_ENDIAN | 4 | 64,
                           CS_MODE_BIG_ENDIAN | 16 | 64,
                           CS_MODE_BIG_ENDIAN | 32 | 128,
                           CS_MODE_BIG_ENDIAN | 8 | 128};
  return run_stream_corpus(CS_ARCH_SH, modes, sizeof(modes) / sizeof(modes[0]),
                           record);
}

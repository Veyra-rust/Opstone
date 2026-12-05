// Compare stable ARM detail and text through the public C ABI in both streaming APIs.
#include <capstone/capstone.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

static void regs(const uint16_t *values, unsigned count) {
  for (unsigned j = 0; j < count; ++j)
    printf("%u,", values[j]);
}

static void record(csh h, const cs_insn *i) {
  printf("%u|%u|%" PRIx64 "|%s|%s|", i->id, i->size, i->address, i->mnemonic, i->op_str);
  for (unsigned j = 0; j < i->size; ++j)
    printf("%02x", i->bytes[j]);
  if (!i->id || !i->detail)
    return;
  const cs_detail *d = i->detail;
  const cs_arm *a = &d->arm;
  printf("|%s|", cs_insn_name(h, i->id));
  for (unsigned j = 0; j < d->groups_count; ++j)
    printf("%u,", d->groups[j]);
  putchar('|'); regs(d->regs_read, d->regs_read_count);
  putchar('|'); regs(d->regs_write, d->regs_write_count);
  cs_regs read, write;
  uint8_t nr = 0, nw = 0;
  printf("|%u|", cs_regs_access(h, i, read, &nr, write, &nw));
  regs(read, nr); putchar('|'); regs(write, nw);
  printf("|%u|%u|%d:%u|%u|%u:%u:%u|%u:%u|%u|", a->cc, a->update_flags,
         a->vector_size, a->vector_data, a->usermode, d->writeback, a->writeback,
         a->post_index, a->cps_mode, a->cps_flag, a->mem_barrier);
  for (unsigned j = 0; j < a->op_count; ++j) {
    const cs_arm_op *o = &a->operands[j];
    printf("%u:", o->type);
    switch (o->type) {
      case ARM_OP_REG: case ARM_OP_SYSREG: printf("%u", o->reg); break;
      case ARM_OP_MEM: printf("%u:%u:%d:%d:%d", o->mem.base, o->mem.index,
               o->mem.scale, o->mem.disp, o->mem.lshift); break;
      case ARM_OP_FP: printf("%a", o->fp); break;
      case ARM_OP_SETEND: printf("%u", o->setend); break;
      default: printf("%d", o->imm); break;
    }
    printf(":%u:%u:%d:%d:%u:%u,", o->shift.type, o->shift.value, o->vector_index,
           o->neon_lane, o->subtracted, o->access);
  }
}
#include "stream_corpus.h"

int main(void) {
  cs_mode modes[16];
  const cs_mode profiles[] = {0, CS_MODE_THUMB, CS_MODE_V8, CS_MODE_THUMB | CS_MODE_V8,
                              CS_MODE_MCLASS, CS_MODE_THUMB | CS_MODE_MCLASS,
                              CS_MODE_V8 | CS_MODE_MCLASS, CS_MODE_V8 | CS_MODE_THUMB | CS_MODE_MCLASS};
  for (unsigned j = 0; j < 16; ++j)
    modes[j] = profiles[j / 2] | ((j & 1) ? CS_MODE_BIG_ENDIAN : 0);
  return run_stream_corpus(CS_ARCH_ARM, modes, 16, record);
}

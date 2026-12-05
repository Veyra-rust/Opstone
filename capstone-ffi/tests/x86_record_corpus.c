// Serialize stable x86 public fields explicitly to avoid reading inactive union
// storage or padding.
#include <capstone/capstone.h>
#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
static void regs(const uint16_t *regs, unsigned n) {
  for (unsigned i = 0; i < n; i++)
    printf("%u,", regs[i]);
}
static void bytes(const uint8_t *b, unsigned n) {
  while (n--)
    printf("%02x", *b++);
}
static void record(csh h, const cs_insn *i, int detailed) {
  printf("%u|%u|%" PRIx64 "|", i->id, i->size, i->address);
  bytes(i->bytes, i->size);
  printf("|%s|%s", i->mnemonic, i->op_str);
  const cs_detail *d = i->detail;
  if (!detailed)
    return;
  if (!d)
    abort();
  const cs_x86 *x = &d->x86;
  putchar('|');
  bytes(x->prefix, 4);
  putchar('|');
  bytes(x->opcode, 4);
  printf("|%u|%u|%u|%u|%" PRId64 "|%u|%d|%u|%u|%u|%u|%u|%u|%" PRIx64
         "|%u|%u|%u|%u|%u|",
         x->rex, x->addr_size, x->modrm, x->sib, x->disp, x->sib_index,
         x->sib_scale, x->sib_base, x->xop_cc, x->sse_cc, x->avx_cc, x->avx_sae,
         x->avx_rm, x->eflags, x->encoding.modrm_offset,
         x->encoding.disp_offset, x->encoding.disp_size, x->encoding.imm_offset,
         x->encoding.imm_size);
  regs(d->regs_read, d->regs_read_count);
  putchar('|');
  regs(d->regs_write, d->regs_write_count);
  putchar('|');
  for (unsigned g = 0; g < d->groups_count; g++)
    printf("%u,", d->groups[g]);
  printf("|%u", d->writeback);
  uint16_t reads[64], writes[64];
  uint8_t nr = 0, nw = 0;
  cs_err e = cs_regs_access(h, i, reads, &nr, writes, &nw);
  printf("|%u|", e);
  regs(reads, nr);
  putchar('|');
  regs(writes, nw);
  printf("|%u|", x->op_count);
  if (x->op_count > 8)
    abort();
  for (unsigned k = 0; k < x->op_count; k++) {
    const cs_x86_op *o = x->operands + k;
    if (k)
      putchar('/');
    printf("%u:", o->type);
    switch (o->type) {
    case X86_OP_REG:
      printf("%u", o->reg);
      break;
    case X86_OP_IMM:
      printf("%" PRId64, o->imm);
      break;
    case X86_OP_MEM:
      printf("%u,%u,%u,%d,%" PRId64, o->mem.segment, o->mem.base, o->mem.index,
             o->mem.scale, o->mem.disp);
      break;
    default:
      putchar('-');
    }
    printf(":%u:%u:%u:%u", o->size, o->access, o->avx_bcast,
           o->avx_zero_opmask);
  }
}
int main(void) {
  const cs_mode modes[] = {CS_MODE_16, CS_MODE_32, CS_MODE_64, 0,
                           6,          10,         12,         14};
  enum { mode_count = sizeof modes / sizeof *modes };
  const size_t syntax[] = {CS_OPT_SYNTAX_INTEL, CS_OPT_SYNTAX_ATT,
                           CS_OPT_SYNTAX_MASM};
  csh handles[mode_count][3];
  cs_insn *slots[mode_count][3];
  for (unsigned m = 0; m < mode_count; m++)
    for (unsigned s = 0; s < 3; s++) {
      if (cs_open(CS_ARCH_X86, modes[m], &handles[m][s]))
        return 1;
      if (cs_option(handles[m][s], CS_OPT_SYNTAX, syntax[s]) ||
          cs_option(handles[m][s], CS_OPT_DETAIL, CS_OPT_ON))
        return 1;
      if (!(slots[m][s] = cs_malloc(handles[m][s])))
        return 1;
    }
  uint8_t row[28];
  while (fread(row, 1, sizeof row, stdin) == sizeof row) {
    unsigned m = row[0], s = row[1], opts = row[2];
    size_t n = row[3];
    uint64_t pc = 0;
    if (m >= mode_count || s > 2 || n > 16)
      return 1;
    for (unsigned i = 0; i < 8; i++)
      pc |= (uint64_t)row[4 + i] << (i * 8);
    csh h = handles[m][s];
    cs_insn *i = NULL, *slot = slots[m][s];
    const uint8_t *p = row + 12;
    if (cs_option(h, CS_OPT_UNSIGNED, opts & 2 ? CS_OPT_ON : CS_OPT_OFF) ||
        cs_option(h, CS_OPT_DETAIL, opts & 4 ? CS_OPT_OFF : CS_OPT_ON))
      return 1;
    cs_opt_mnem rename = {X86_INS_NOP, "lock"};
    if (opts & 16) {
      rename.id = X86_INS_VPCMP;
      rename.mnemonic = "prefix";
    } else if (opts & 32) {
      rename.id = X86_INS_VPCMPB;
      rename.mnemonic = "byte";
    }
    if ((opts & 56) && cs_option(h, CS_OPT_MNEMONIC, (size_t)&rename))
      return 1;
    if (opts & 1) {
      if (cs_disasm_iter(h, &p, &n, &pc, slot))
        i = slot;
    } else if (cs_disasm(h, p, n, pc, 1, &i)) {
      n -= i->size;
      pc += i->size;
    } else {
      i = NULL;
    }
    if (i) {
      record(h, i, !(opts & 4));
      if (!(opts & 1))
        cs_free(i, 1);
    }
    rename.mnemonic = NULL;
    if ((opts & 56) && cs_option(h, CS_OPT_MNEMONIC, (size_t)&rename))
      return 1;
    printf("#%zu,%" PRIx64 "\n", n, pc);
  }
  for (unsigned m = 0; m < mode_count; m++)
    for (unsigned s = 0; s < 3; s++) {
      cs_free(slots[m][s], 1);
      cs_close(&handles[m][s]);
    }
  return ferror(stdin) || ferror(stdout);
}

// Feed fixed-size binary requests from check_bpf.py to the public C API.
#include <capstone/capstone.h>
#include <inttypes.h>
#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>

static void registers(const cs_regs values, unsigned n) {
  for (unsigned j = 0; j < n; ++j)
    printf("%u,", values[j]);
}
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
  registers(d->regs_read, d->regs_read_count);
  putchar('|');
  registers(d->regs_write, d->regs_write_count);
  cs_regs read, write;
  uint8_t nread = 0, nwrite = 0;
  if (cs_regs_access(h, i, read, &nread, write, &nwrite) != CS_ERR_OK)
    exit(EXIT_FAILURE);
  putchar('|');
  registers(read, nread);
  putchar('|');
  registers(write, nwrite);
  putchar('|');
  for (unsigned j = 0; j < d->bpf.op_count; ++j) {
    const cs_bpf_op *o = &d->bpf.operands[j];
    printf("%u:", o->type);
    switch (o->type) {
    case BPF_OP_REG:
      printf("%u=%s:%u", o->reg, cs_reg_name(h, o->reg), o->access);
      break;
    case BPF_OP_IMM:
      printf("%" PRIx64, o->imm);
      break;
    case BPF_OP_OFF:
      printf("%x", o->off);
      break;
    case BPF_OP_MEM:
      printf("%u:%x", o->mem.base, o->mem.disp);
      break;
    case BPF_OP_MMEM:
      printf("%x", o->mmem);
      break;
    case BPF_OP_MSH:
      printf("%x", o->msh);
      break;
    case BPF_OP_EXT:
      printf("%x", o->ext);
      break;
    default:
      exit(EXIT_FAILURE);
    }
    putchar(',');
  }
  putchar('|');
  for (unsigned t = BPF_OP_REG; t <= BPF_OP_EXT; ++t) {
    int count = cs_op_count(h, i, t);
    if (count > 0)
      printf("%u:%d:%d,", t, count, cs_op_index(h, i, t, count));
  }
  // Non-register access is unassigned in BPFInstPrinter.c. Report it
  // separately so ordinary and zero-initialized C builds can be compared.
  putchar('|');
  for (unsigned j = 0; j < d->bpf.op_count; ++j) {
    if (d->bpf.operands[j].type != BPF_OP_REG)
      printf("%u,", d->bpf.operands[j].access);
  }
}
int main(void) {
  csh handles[4];
  cs_insn *slots[4];
  for (unsigned m = 0; m < 4; ++m) {
    cs_mode mode =
        (m & 1 ? CS_MODE_BPF_EXTENDED : 0) | (m & 2 ? CS_MODE_BIG_ENDIAN : 0);
    if (cs_open(CS_ARCH_BPF, mode, &handles[m]))
      return EXIT_FAILURE;
    if (cs_option(handles[m], CS_OPT_DETAIL, CS_OPT_ON))
      return EXIT_FAILURE;
    if (!(slots[m] = cs_malloc(handles[m])))
      return EXIT_FAILURE;
  }
  uint8_t query[36];
  while (fread(query, 1, sizeof query, stdin) == sizeof query) {
    unsigned m = query[0], flags = query[1];
    size_t length = query[2];
    if (m >= 4 || length > 32)
      return EXIT_FAILURE;
    const uint8_t *data = query + 4, *next = data;
    size_t remaining = length, limit = (flags & 2) ? 0 : 1, count = 0;
    uint64_t pc = query[3] ? UINT64_MAX - 7 : 0x1000;
    if (cs_option(handles[m], CS_OPT_SKIPDATA,
                  flags & 4 ? CS_OPT_ON : CS_OPT_OFF))
      return EXIT_FAILURE;
    if (flags & 1) {
      while ((!limit || count < limit) &&
             cs_disasm_iter(handles[m], &next, &remaining, &pc, slots[m])) {
        if (count++)
          putchar(';');
        record(handles[m], slots[m]);
      }
    } else {
      cs_insn *all = NULL;
      count = cs_disasm(handles[m], data, length, pc, limit, &all);
      for (size_t j = 0; j < count; ++j) {
        if (j)
          putchar(';');
        record(handles[m], &all[j]);
        remaining -= all[j].size;
        pc += all[j].size;
      }
      if (count)
        cs_free(all, count);
    }
    printf("#%zu,%zu,%" PRIx64 "\n", count, remaining, pc);
  }
  for (unsigned m = 0; m < 4; ++m) {
    cs_free(slots[m], 1);
    cs_close(&handles[m]);
  }
  return ferror(stdin) ? EXIT_FAILURE : EXIT_SUCCESS;
}

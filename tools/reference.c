/* Test tooling linked to the pinned Capstone archive. See upstream notices. */
#include "MCInst.h"
#include "SStream.h"
#include "cs_priv.h"
#include <capstone/capstone.h>
#include <ctype.h>
#include <inttypes.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

static void fail(const char *message) {
  fprintf(stderr, "%s\n", message);
  exit(1);
}

static const char *boolean(bool value) { return value ? "true" : "false"; }

static void string(const char *s) {
  putchar('"');
  for (; *s; ++s) {
    unsigned char c = *s;
    if (c == '"' || c == '\\')
      printf("\\%c", c);
    else if (c < 32)
      printf("\\u%04x", c);
    else
      putchar(c);
  }
  putchar('"');
}

static void regs(const cs_regs items, unsigned count) {
  putchar('[');
  for (unsigned i = 0; i < count; ++i)
    printf("%s%u", i ? "," : "", items[i]);
  putchar(']');
}

static void operand(const cs_aarch64_op *op) {
  printf("{\"type\":%u,\"value\":", op->type);
  switch (op->type) {
  case AARCH64_OP_INVALID:
    printf("null");
    break;
  case AARCH64_OP_REG:
  case AARCH64_OP_MEM_REG:
    printf("%u", op->reg);
    break;
  case AARCH64_OP_IMM:
  case AARCH64_OP_CIMM:
  case AARCH64_OP_MEM_IMM:
  case AARCH64_OP_IMPLICIT_IMM_0:
    printf("%" PRId64, op->imm);
    break;
  case AARCH64_OP_FP:
    printf("%.17g", op->fp);
    break;
  case AARCH64_OP_MEM:
    printf("[%u,%u,%" PRId64 "]", op->mem.base, op->mem.index, op->mem.disp);
    break;
  case AARCH64_OP_SYSREG:
  case AARCH64_OP_SYSIMM:
  case AARCH64_OP_SYSALIAS:
    printf("[%u,%d]", op->sysop.sub_type,
           op->type == AARCH64_OP_SYSREG   ? op->sysop.reg.raw_val
           : op->type == AARCH64_OP_SYSIMM ? op->sysop.imm.raw_val
                                           : op->sysop.alias.raw_val);
    break;
  case AARCH64_OP_IMM_RANGE:
    printf("[%u,%u]", op->imm_range.first, op->imm_range.offset);
    break;
  case AARCH64_OP_PRED:
    printf("[%u,%u,%d]", op->pred.reg, op->pred.vec_select, op->pred.imm_index);
    break;
  case AARCH64_OP_SME:
    printf("[%u,%u,%u,%s,%s,", op->sme.type, op->sme.tile, op->sme.slice_reg,
           boolean(op->sme.is_vertical), boolean(op->sme.has_range_offset));
    if (op->sme.has_range_offset)
      printf("[%u,%u]", op->sme.slice_offset.imm_range.first,
             op->sme.slice_offset.imm_range.offset);
    else
      printf("%u", op->sme.slice_offset.imm);
    putchar(']');
    break;
  default:
    fail("Unexpected C operand type in oracle");
  }
  printf(",\"access\":%u,\"shift\":[%u,%u],\"ext\":%u,\"vas\":%u,\"lane\":%d,"
         "\"vreg\":%s,\"list\":%s}",
         op->access, op->shift.type, op->shift.value, op->ext, op->vas,
         op->vector_index, boolean(op->is_vreg), boolean(op->is_list_member));
}

static csh make_handle(unsigned flags) {
  csh h;
  cs_mode mode = 0;
  if (flags & 1)
    mode |= CS_MODE_BIG_ENDIAN;
  if (flags & 2)
    mode |= CS_MODE_APPLE_PROPRIETARY;
  if (cs_open(CS_ARCH_AARCH64, mode, &h))
    fail("cs_open failed");
  if (cs_option(h, CS_OPT_DETAIL,
                CS_OPT_ON | ((flags & 8) ? CS_OPT_DETAIL_REAL : 0)))
    fail("cs_option(detail)");
  if (flags & 4)
    cs_option(h, CS_OPT_ONLY_OFFSET_BRANCH, CS_OPT_ON);
  if (flags & 16)
    cs_option(h, CS_OPT_SYNTAX, CS_OPT_SYNTAX_CS_REG_ALIAS);
  if (flags & 64)
    cs_option(h, CS_OPT_UNSIGNED, CS_OPT_ON);
  if (flags & 32)
    cs_option(h, CS_OPT_SYNTAX, CS_OPT_SYNTAX_AARCH64_EXPLICIT_WIDE_IMM);
  return h;
}

static void print_record(csh h, const cs_insn *insn) {
  const cs_aarch64 *a = &insn->detail->aarch64;
  printf("{\"id\":%u,\"alias_id\":", insn->id);
  if (insn->is_alias)
    printf("%" PRIu64, insn->alias_id);
  else
    printf("null");
  printf(",\"size\":%u,\"mnemonic\":", insn->size);
  string(insn->mnemonic);
  printf(",\"op_str\":");
  string(insn->op_str);
  printf(",\"operands\":[");
  for (unsigned i = 0; i < a->op_count; ++i) {
    if (i)
      putchar(',');
    operand(&a->operands[i]);
  }
  cs_regs read, write;
  uint8_t nr, nw;
  if (cs_regs_access(h, insn, read, &nr, write, &nw))
    fail("cs_regs_access failed");
  printf("],\"read\":");
  regs(read, nr);
  printf(",\"write\":");
  regs(write, nw);
  printf(",\"writeback\":%s,\"post_index\":%s,\"cc\":%u,\"update_flags\":%s,"
         "\"illegal\":%s}\n",
         boolean(insn->detail->writeback), boolean(a->post_index), a->cc,
         boolean(a->update_flags), boolean(insn->illegal));
}

static void record(csh h, const uint8_t *bytes, size_t size, uint64_t addr) {
  cs_insn *insn;
  if (!cs_disasm(h, bytes, size, addr, 1, &insn)) {
    puts(size < 4 ? "{\"error\":\"truncated\"}" : "{\"error\":\"invalid\"}");
    return;
  }
  print_record(h, insn);
  cs_free(insn, 1);
}

static void stream(const char *path, uint64_t address) {
  FILE *file = fopen(path, "rb");
  if (!file || fseek(file, 0, SEEK_END))
    fail("cannot open stream");
  long length = ftell(file);
  if (length <= 0)
    fail("invalid stream length");
  rewind(file);
  uint8_t *bytes = malloc(length);
  if (!bytes || fread(bytes, 1, length, file) != (size_t)length)
    fail("cannot read stream");
  fclose(file);
  csh handle = make_handle(0);
  cs_insn *insn = cs_malloc(handle);
  if (!insn)
    fail("cs_malloc failed");
  const uint8_t *next = bytes;
  size_t remaining = length;
  while (cs_disasm_iter(handle, &next, &remaining, &address, insn))
    print_record(handle, insn);
  if (remaining)
    fail("integration stream contains a rejected instruction");
  cs_free(insn, 1);
  cs_close(&handle);
  free(bytes);
}

static void query(void) {
  csh handles[128] = {0};
  char line[128], hex[33];
  uint64_t address;
  unsigned flags;
  while (fgets(line, sizeof(line), stdin)) {
    if (sscanf(line, "%" SCNx64 "%u %32s", &address, &flags, hex) != 3 ||
        flags >= 128)
      fail("invalid request");
    if (!handles[flags])
      handles[flags] = make_handle(flags);
    uint8_t bytes[16] = {0};
    size_t len = strcmp(hex, "-") ? strlen(hex) : 0;
    if ((len % 2) || len > 2 * sizeof(bytes))
      fail("invalid hex length");
    for (size_t i = 0; i < len; i += 2) {
      if (!isxdigit((unsigned char)hex[i]) ||
          !isxdigit((unsigned char)hex[i + 1]))
        fail("invalid hex byte");
      unsigned value;
      sscanf(hex + i, "%2x", &value);
      bytes[i / 2] = value;
    }
    record(handles[flags], bytes, len / 2, address);
  }
  for (unsigned i = 0; i < 128; ++i)
    if (handles[i])
      cs_close(&handles[i]);
}

static double now(void) {
  struct timespec t;
  if (clock_gettime(CLOCK_MONOTONIC, &t))
    fail("clock_gettime");
  return t.tv_sec + t.tv_nsec * 1e-9;
}

typedef struct {
  MCInst mc;
  cs_insn insn;
  cs_detail detail;
} Snapshot;

/* Same phase boundary as cs_disasm_iter. The printer completes detail fields.
 */
static bool decode(csh h, const uint8_t *bytes, size_t length, uint64_t address,
                   Snapshot *out) {
  cs_struct *state = (cs_struct *)(uintptr_t)h;
  MCInst_Init(&out->mc, state->arch);
  out->insn.detail = &out->detail;
  out->insn.address = address;
  out->mc.address = address;
  out->mc.csh = state;
  out->mc.flat_insn = &out->insn;
  if (!state->disasm(h, bytes, length, &out->mc, &out->insn.size, address,
                     state->getinsn_info))
    return false;
  state->insn_id(state, &out->insn, out->mc.Opcode);
  return true;
}

static void raw_query(void) {
  csh handles[2] = {make_handle(0), make_handle(2)};
  unsigned apple;
  uint32_t word;
  while (scanf("%u %" SCNx32, &apple, &word) == 2) {
    uint8_t bytes[4] = {word, word >> 8, word >> 16, word >> 24};
    Snapshot s = {0};
    if (apple > 1)
      fail("raw: expected Apple flag 0 or 1");
    if (!decode(handles[apple], bytes, 4, 0, &s)) {
      puts("-");
      continue;
    }
    printf("%u %u", s.mc.Opcode, s.insn.illegal);
    for (unsigned j = 0; j < s.mc.size; ++j) {
      MCOperand *op = MCInst_getOperand(&s.mc, j);
      if (MCOperand_isReg(op))
        printf(" r%u", MCOperand_getReg(op));
      else if (MCOperand_isImm(op))
        printf(" i%" PRId64, MCOperand_getImm(op));
      else
        fail("raw: unrecognized operand type");
    }
    putchar('\n');
  }
  for (unsigned i = 0; i < 2; ++i)
    cs_close(&handles[i]);
}

static uint64_t consume_access(csh h, cs_insn *insn) {
  cs_regs read, write;
  uint8_t nr, nw;
  if (cs_regs_access(h, insn, read, &nr, write, &nw))
    fail("cs_regs_access failed");
  switch (((cs_struct *)(uintptr_t)h)->arch) {
  case CS_ARCH_X86:
    return nr + nw + insn->detail->x86.op_count;
  case CS_ARCH_ARM:
    return nr + nw + insn->detail->arm.op_count;
  default:
    return nr + nw + insn->detail->aarch64.op_count;
  }
}

static uint64_t format(csh h, Snapshot *s) {
  cs_struct *state = (cs_struct *)(uintptr_t)h;
  SStream stream;
  SStream_Init(&stream);
  SStream_opt_unum(&stream, state->imm_unsigned);
  state->printer(&s->mc, &stream, state->printer_info);
  SStream_trimls(&stream);
  if (MCInst_getOpcodePub(&s->mc))
    s->insn.id = MCInst_getOpcodePub(&s->mc);
  if (state->post_printer)
    state->post_printer(h, &s->insn, &stream, &s->mc);
  SStream_extract_mnem_opstr(&stream, s->insn.mnemonic,
                             sizeof(s->insn.mnemonic), s->insn.op_str,
                             sizeof(s->insn.op_str));
  for (char *p = s->insn.mnemonic; *p; ++p) {
    if (*p == '|')
      *p = ' ';
  }
  return strlen(s->insn.mnemonic) + strlen(s->insn.op_str) +
         consume_access(h, &s->insn);
}

static csh benchmark_handle(const char *mode) {
  if (!strcmp(mode, "a64"))
    return make_handle(0);
  cs_arch arch;
  cs_mode flags;
  if (!strcmp(mode, "arm") || !strcmp(mode, "thumb")) {
    arch = CS_ARCH_ARM;
    flags = !strcmp(mode, "arm") ? CS_MODE_ARM : CS_MODE_THUMB;
  } else if (!strcmp(mode, "x32") || !strcmp(mode, "x64")) {
    arch = CS_ARCH_X86;
    flags = !strcmp(mode, "x32") ? CS_MODE_32 : CS_MODE_64;
  } else {
    fail("unknown benchmark mode");
    return 0;
  }
  csh h;
  if (cs_open(arch, flags, &h) || cs_option(h, CS_OPT_DETAIL, CS_OPT_ON))
    fail("cannot open detail-enabled benchmark handle");
  return h;
}

static void bench(const char *mode, const char *path, unsigned repeats) {
  FILE *f = fopen(path, "rb");
  if (!f || fseek(f, 0, SEEK_END))
    fail("opening corpus");
  long length = ftell(f);
  if (length <= 0 || !repeats)
    fail("invalid corpus or iterations");
  rewind(f);
  uint8_t *bytes = malloc(length);
  if (!bytes || fread(bytes, 1, length, f) != (size_t)length)
    fail("reading corpus");
  fclose(f);
  csh h = benchmark_handle(mode);
  cs_insn *insn = cs_malloc(h);
  if (!insn)
    fail("cs_malloc failed");
  const uint8_t *next = bytes;
  size_t remaining = length, count = 0;
  uint64_t addr = 0x1000;
  while (cs_disasm_iter(h, &next, &remaining, &addr, insn))
    ++count;
  if (remaining)
    fail("invalid benchmark instruction");
  Snapshot *decoded = calloc(count, sizeof(*decoded)),
           *work = calloc(count, sizeof(*work));
  if (!decoded || !work)
    fail("allocating benchmark snapshots");
  next = bytes;
  remaining = length;
  addr = 0x1000;
  csh oracle = benchmark_handle(mode);
  for (size_t i = 0; i < count; ++i) {
    Snapshot *s = &decoded[i];
    if (!decode(h, next, remaining, addr, s) ||
        !cs_disasm_iter(oracle, &next, &remaining, &addr, insn) ||
        s->insn.size != insn->size)
      fail("benchmark decode boundaries differ");
    memcpy(s->insn.bytes, insn->bytes, insn->size);
    Snapshot copy = *s;
    copy.mc.flat_insn = &copy.insn;
    copy.insn.detail = &copy.detail;
    format(h, &copy);
    if (strcmp(insn->mnemonic, copy.insn.mnemonic) ||
        strcmp(insn->op_str, copy.insn.op_str) ||
        consume_access(oracle, insn) != consume_access(h, &copy.insn))
      fail("snapshot rendering differs from cs_disasm_iter");
  }
  cs_close(&oracle);
  uint64_t checksum = 0;
  double start = now();
  Snapshot scratch = {0};
  for (unsigned round = 0; round < repeats; ++round) {
    size_t offset = 0;
    while (offset < (size_t)length) {
      if (!decode(h, bytes + offset, (size_t)length - offset, 0x1000 + offset,
                  &scratch))
        fail("invalid benchmark instruction");
      checksum += scratch.mc.Opcode + scratch.mc.size;
      offset += scratch.insn.size;
    }
  }
  double decode_seconds = now() - start, format_seconds = 0;
  for (unsigned round = 0; round < repeats; ++round) {
    memcpy(work, decoded, count * sizeof(*decoded));
    for (size_t i = 0; i < count; ++i) {
      work[i].mc.flat_insn = &work[i].insn;
      work[i].insn.detail = &work[i].detail;
    }
    start = now();
    for (size_t i = 0; i < count; ++i)
      checksum += format(h, &work[i]);
    format_seconds += now() - start;
  }
  start = now();
  for (unsigned round = 0; round < repeats; ++round) {
    uint64_t addr = 0x1000;
    size_t remaining = length;
    const uint8_t *p = bytes;
    while (remaining) {
      if (!cs_disasm_iter(h, &p, &remaining, &addr, insn))
        fail("cs_disasm_iter failed");
      checksum += consume_access(h, insn) + strlen(insn->mnemonic) +
                  strlen(insn->op_str);
    }
  }
  double total_seconds = now() - start;
  printf(
      "{\"decode_seconds\":%.9f,\"format_seconds\":%.9f,\"total_seconds\":%.9f,"
      "\"iterations\":%" PRIu64 ",\"checksum\":%" PRIu64 "}\n",
      decode_seconds, format_seconds, total_seconds, (uint64_t)count * repeats,
      checksum);
  cs_free(insn, 1);
  free(work);
  free(decoded);
  free(bytes);
  cs_close(&h);
}

int main(int argc, char **argv) {
  if (argc == 1)
    query();
  else if (argc == 2 && !strcmp(argv[1], "raw"))
    raw_query();
  else if (argc == 4 && !strcmp(argv[1], "stream"))
    stream(argv[2], strtoull(argv[3], NULL, 16));
  else if (argc == 4 && !strcmp(argv[1], "bench"))
    bench("a64", argv[2], (unsigned)strtoul(argv[3], NULL, 10));
  else if (argc == 5 && !strcmp(argv[1], "bench"))
    bench(argv[2], argv[3], (unsigned)strtoul(argv[4], NULL, 10));
  else
    fail("usage: reference [raw | stream file address-hex | bench [mode] corpus.bin "
         "rounds]");
  return 0;
}

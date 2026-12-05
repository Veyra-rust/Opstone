// Public Capstone 5 ABI inventory. Link the same client separately to each
// engine.
#include <capstone/capstone.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define LIMITS(a) {a##_INS_ENDING, a##_REG_ENDING, a##_GRP_ENDING}
static const unsigned limits[CS_ARCH_MAX][3] = {
    LIMITS(ARM),     LIMITS(ARM64),
    LIMITS(MIPS),    LIMITS(X86),
    LIMITS(PPC),     LIMITS(SPARC),
    LIMITS(SYSZ),    LIMITS(XCORE),
    LIMITS(M68K),    LIMITS(TMS320C64X),
    LIMITS(M680X),   {EVM_INS_ENDING, 0, EVM_GRP_ENDING},
    LIMITS(MOS65XX), {WASM_INS_ENDING, 0, WASM_GRP_ENDING},
    LIMITS(BPF),     LIMITS(RISCV),
    LIMITS(SH),      LIMITS(TRICORE)};
static const unsigned initial_mode[] = {0, 0, 4, 8, 4, 0x80000000U, 0, 0, 2,
                                        0, 2, 0, 2, 0, 0,           1, 0, 2};

static void option(csh h, unsigned arch, uint32_t mode, unsigned type,
                   size_t v) {
  cs_err status = cs_option(h, (cs_opt_type)type, v);
  printf("option %u %08" PRIx32 " %u %zx\t%u %u\n", arch, mode, type, v, status,
         cs_errno(h));
}

static void modes(void) {
  unsigned arch;
  uint32_t mode;
  while (scanf("%u %" SCNx32, &arch, &mode) == 2) {
    csh h = 0, baseline = 0;
    cs_err result = cs_open((cs_arch)arch, (cs_mode)mode, &h);
    printf("open %u %08" PRIx32 "\t%u %u\n", arch, mode, result, !!h);
    if (h)
      cs_close(&h);
    if (arch >= CS_ARCH_MAX)
      continue;
    if (cs_open((cs_arch)arch, (cs_mode)initial_mode[arch], &baseline))
      continue;
    option(baseline, arch, initial_mode[arch], CS_OPT_MODE, mode);
#if SIZE_MAX > UINT32_MAX
    option(baseline, arch, initial_mode[arch], CS_OPT_MODE,
           (UINT64_C(1) << 32) | mode);
#endif
    cs_close(&baseline);
  }
}

// Each accepted flag combination is used both at open and on an existing
// handle. Some backends retain their initial CPU when CS_OPT_MODE changes.
static void decode_profiles(unsigned arch, uint32_t mode) {
  for (unsigned change = 0; change < 2; change++) {
    csh h = 0;
    if (cs_open((cs_arch)arch, (cs_mode)(change ? initial_mode[arch] : mode), &h))
      continue;
    if (change)
      cs_option(h, CS_OPT_MODE, mode);
    cs_option(h, CS_OPT_DETAIL, CS_OPT_ON);
    cs_insn *slot = cs_malloc(h);
    if (!slot)
      exit(EXIT_FAILURE);
    for (unsigned sample = 0; sample < 32; sample++) {
      uint8_t input[16] = {0};
      if (sample) {
        for (unsigned j = 0; j < sizeof(input); j++)
          input[j] = (uint8_t)(73 * sample + (37 + sample) * j);
      }
      size_t len = sample % 4 == 3 ? 1 + (sample / 4) % 4 : sizeof(input);
      for (unsigned iter = 0; iter < 2; iter++) {
        const uint8_t *cursor = input;
        size_t left = len;
        uint64_t pc = UINT64_MAX - 7;
        cs_insn *row = slot;
        bool ok = iter ? cs_disasm_iter(h, &cursor, &left, &pc, slot)
                       : cs_disasm(h, input, len, pc, 1, &row) != 0;
        printf("mode-record %u %08" PRIx32 " %u %u %u ", arch, mode, change,
               sample, iter);
        for (size_t j = 0; j < len; j++)
          printf("%02x", (unsigned)input[j]);
        printf("\t%u|%u|%zu|%zu|%" PRIu64, ok, cs_errno(h),
               (size_t)(cursor - input), left, pc);
        if (ok) {
          if (row->size > sizeof(row->bytes) || !row->detail)
            exit(EXIT_FAILURE);
          printf("|%u|%u|%" PRIu64 "|%s|%s|", row->id, row->size,
                 row->address, row->mnemonic, row->op_str);
          for (size_t j = 0; j < row->size; j++)
            printf("%02x", (unsigned)row->bytes[j]);
          const cs_detail *d = row->detail;
          putchar('|');
          for (unsigned j = 0; j < d->groups_count; j++)
            printf("%u,", d->groups[j]);
          putchar('|');
          for (unsigned j = 0; j < d->regs_read_count; j++)
            printf("%u,", d->regs_read[j]);
          putchar('|');
          for (unsigned j = 0; j < d->regs_write_count; j++)
            printf("%u,", d->regs_write[j]);
          printf("|%u", d->writeback);
        }
        putchar('\n');
        if (!iter && ok)
          cs_free(row, 1);
      }
    }
    cs_free(slot, 1);
    cs_close(&h);
  }
}

static void profile(unsigned arch, uint32_t mode, const char *section) {
  csh h = 0;
  if (cs_open((cs_arch)arch, (cs_mode)mode, &h))
    return;
  if (!strcmp(section, "options")) {
    const size_t values[] = {
        0,
        1,
        2,
        3,
        4,
        5,
        6,
        7,
        8,
        15,
        31,
        255,
        UINT32_MAX,
#if SIZE_MAX > UINT32_MAX
        UINT64_C(1) << 32,
        (UINT64_C(1) << 32) | 3,
        SIZE_MAX,
#endif
    };
    const unsigned opts[] = {CS_OPT_SYNTAX,
                             CS_OPT_DETAIL,
                             CS_OPT_SKIPDATA,
                             CS_OPT_UNSIGNED,
                             CS_OPT_NO_BRANCH_OFFSET,
                             CS_OPT_INVALID,
                             10,
                             UINT32_MAX};
    for (unsigned opt = 0; opt < sizeof(opts) / sizeof(*opts); opt++)
      for (unsigned n = 0; n < sizeof(values) / sizeof(*values); n++)
        option(h, arch, mode, opts[opt], values[n]);
    cs_opt_skipdata skip = {0};
    cs_opt_mnem custom = {0};
    cs_err a = cs_option(h, CS_OPT_SKIPDATA_SETUP, (size_t)&skip);
    printf("pointer-option %u %08" PRIx32 " skip\t%u %u\n", arch, mode, a,
           cs_errno(h));
    a = cs_option(h, CS_OPT_MNEMONIC, (size_t)&custom);
    printf("pointer-option %u %08" PRIx32 " name\t%u %u\n", arch, mode, a,
           cs_errno(h));
  } else {
    // Only ARM changes its name table with syntax. Each other architecture
    // still checks every accepted bit combination, including endian flags.
    unsigned syntaxes = arch == CS_ARCH_ARM ? 6 : 1;
    for (unsigned syntax = 0; syntax < syntaxes; syntax++) {
      if (syntax)
        cs_option(h, CS_OPT_SYNTAX, syntax);
      for (unsigned kind = 0; kind < 3; kind++) {
        // A null register callback is valid (e.g. EVM and WASM).
        unsigned end = limits[arch][kind];
        for (unsigned j = 0; j < end + 3; j++) {
          unsigned id = j < end        ? j
                        : j == end     ? end + 1
                        : j == end + 1 ? UINT16_MAX
                                       : UINT32_MAX;
          // TriCore's register printer has a one-based table and
          // accepts only 1..TRICORE_REG_ENDING. Invalid names have
          // no defined C observation; verify the Rust behavior separately.
          if (arch == CS_ARCH_TRICORE && kind == 1 && (!id || id >= end))
            continue;
          const char *name = kind == 0   ? cs_insn_name(h, id)
                             : kind == 1 ? cs_reg_name(h, id)
                                         : cs_group_name(h, id);
          printf("name %u %08" PRIx32 " %u %u %u\t%s\n", arch, mode, syntax,
                 kind, id, name ? name : "<null>");
        }
      }
    }
  }
  cs_close(&h);
}

static void query_errors(void) {
  for (unsigned arch = 0; arch < CS_ARCH_MAX; arch++) {
    csh h = 0;
    if (cs_open((cs_arch)arch, (cs_mode)initial_mode[arch], &h))
      continue;
    cs_option(h, CS_OPT_DETAIL, CS_OPT_ON);
    cs_insn *row = NULL;
    // Public detail functions also work on a caller-owned record copy.
    for (unsigned n = 0; n < 256 && !row; n++) {
      uint8_t b[16] = {0};
      b[0] = (uint8_t)n;
      b[3] = (uint8_t)n;
      cs_disasm(h, b, sizeof(b), 0, 1, &row);
    }
    printf("query-source %u\t%u\n", arch, row ? row->id : 0);
    if (!row) {
      cs_close(&h);
      continue;
    }
    const size_t detail[] = {
        CS_OPT_OFF,
        1,
        CS_OPT_ON,
        UINT32_MAX,
#if SIZE_MAX > UINT32_MAX
        (size_t)UINT32_MAX + 1,
        ((size_t)UINT32_MAX + 1) | 3,
#endif
    };
    for (unsigned b = 0; b < sizeof(detail) / sizeof(*detail); b++) {
      cs_option(h, CS_OPT_DETAIL, detail[b]);
      for (unsigned state = 0; state < 3; state++) {
        cs_insn copy = *row;
        if (state == 1)
          copy.id = 0;
        if (state == 2)
          copy.detail = NULL;
        uint8_t rc = 63, wc = 63;
        cs_regs reads = {0}, writes = {0};
        const unsigned g = cs_insn_group(h, &copy, 1), ge = cs_errno(h);
        const unsigned rr = cs_reg_read(h, &copy, 1), re = cs_errno(h);
        const unsigned wr = cs_reg_write(h, &copy, 1), we = cs_errno(h);
        const unsigned acc = cs_regs_access(h, &copy, reads, &rc, writes, &wc),
                       ae = cs_errno(h);
        const int cnt = cs_op_count(h, &copy, 1);
        unsigned ce = cs_errno(h);
        const int idx = cs_op_index(h, &copy, 1, 1);
        unsigned ie = cs_errno(h);
        printf("queries %u %zx %u\t%u %u %u %u %u %u %u %u %u %u %d %u %d %u\n",
               arch, detail[b], state, g, ge, rr, re, wr, we, acc, ae, rc, wc,
               cnt, ce, idx, ie);
      }
    }
    cs_free(row, 1);
    cs_close(&h);
  }
  cs_regs r = {0}, w = {0};
  uint8_t rc = 0, wc = 0;
  printf("zero access\t%u\n", cs_regs_access(0, NULL, r, &rc, w, &wc));
}
static void thumb_state(void) {
  csh h = 0;
  cs_open(CS_ARCH_ARM, CS_MODE_THUMB, &h);
  cs_option(h, CS_OPT_DETAIL, CS_OPT_ON);
  cs_insn *slot = cs_malloc(h);
  const uint8_t instructions[][2] = {{0x08, 0xbf}, {0x01, 0x20}};
  // Bulk calls reset the handle IT block. Iterators use its remaining slots
  // even at a new PC. Alternate entry points in both directions.
  const unsigned bulk[] = {1, 0, 0, 0, 0, 1, 0},
                 words[] = {0, 1, 0, 1, 0, 1, 1};
  for (unsigned i = 0; i < sizeof(words) / sizeof(*words); i++) {
    cs_insn *row = slot;
    const uint8_t *b = instructions[words[i]];
    uint64_t pc = 0x1000 + i * 0x10;
    size_t size = 2, n = 0;
    if (bulk[i])
      n = cs_disasm(h, b, size, pc, 1, &row);
    else
      n = cs_disasm_iter(h, &b, &size, &pc, row);
    printf("thumb-state %u\t%zu %s %d %u\n", i, n, n ? row->mnemonic : "",
           n ? row->detail->arm.cc : 0, cs_errno(h));
    if (bulk[i] && n)
      cs_free(row, n);
  }
  cs_free(slot, 1);
  cs_close(&h);
}

static void defaults(void) {
  query_errors();
  thumb_state();
  for (unsigned f = 0; f < 4; f++) {
    int major = -1, minor = -1;
    unsigned version =
        cs_version((f & 1) ? &major : NULL, (f & 2) ? &minor : NULL);
    printf("version %u\t%u %d %d\n", f, version, major, minor);
  }
  const int features[] = {-1,          CS_ARCH_MAX,     CS_ARCH_MAX + 1,
                          CS_ARCH_ALL, CS_SUPPORT_DIET, CS_SUPPORT_X86_REDUCE};
  for (unsigned a = 0; a < CS_ARCH_MAX; a++)
    printf("support %u\t%u\n", a, cs_support(a));
  for (unsigned i = 0; i < sizeof(features) / sizeof(*features); i++)
    printf("support %d\t%u\n", features[i], cs_support(features[i]));
  for (unsigned e = 0; e <= CS_ERR_X86_MASM + 1; e++)
    printf("strerror %u\t%s\n", e, cs_strerror(e));
  printf("zero errno\t%u\n", cs_errno(0));
  csh zero = 0;
  cs_err err = cs_close(&zero);
  printf("zero close\t%u %zu\n", err, zero);
  const uint8_t sample[] = {0x90, 0x90, 0x0f}, *cursor = sample;
  uint64_t pc = 0xffffffffffffffffULL;
  size_t len = sizeof(sample);
  cs_insn *out = (cs_insn *)(uintptr_t)1;
  size_t n = cs_disasm(0, sample, len, pc, 1, &out);
  printf("zero bulk\t%zu %u\n", n, out == (cs_insn *)(uintptr_t)1);
  csh h = 0;
  cs_open(CS_ARCH_X86, CS_MODE_64, &h);
  cs_option(h, CS_OPT_DETAIL, CS_OPT_ON);
  cs_insn *slot = cs_malloc(h);
  for (unsigned k = 0; k < 4; k++) {
    bool ok = cs_disasm_iter(h, &cursor, &len, &pc, slot);
    printf("iter step %u\t%u %zu %zu %" PRIu64 " %" PRIu64 " %u\n", k, ok,
           (size_t)(cursor - sample), len, pc, slot->address, cs_errno(h));
  }
  // A zero-length request on an ordinary handle resets errno in bulk mode,
  // while the iterator returns before touching its handle.
  cs_option(h, CS_OPT_SYNTAX, UINT32_MAX);
  size_t empty = 0;
  bool ok = cs_disasm_iter(h, &cursor, &empty, &pc, slot);
  printf("iter empty\t%u %u\n", ok, cs_errno(h));
  out = (cs_insn *)(uintptr_t)1;
  n = cs_disasm(h, sample, 0, 0, 1, &out);
  printf("bulk empty\t%zu %u %u\n", n, out == NULL, cs_errno(h));
  if (n)
    cs_free(out, n);
  cs_free(slot, 1);
  // The caller can also supply its own cs_insn and cs_detail buffers.
  cs_insn local = {0};
  cs_detail attached = {0};
  local.detail = &attached;
  size_t left = sizeof(sample);
  const uint8_t *ptr = sample;
  pc = 0x8000;
  for (unsigned k = 0; k < 2; k++) {
    cs_option(h, CS_OPT_DETAIL, k ? CS_OPT_OFF : CS_OPT_ON);
    ok = cs_disasm_iter(h, &ptr, &left, &pc, &local);
    printf("caller-slot %u\t%u %u %s %" PRIu64 " %zu %u %u\n", k, ok, local.id,
           local.mnemonic, pc, left, local.detail == &attached, cs_errno(h));
  }
  cs_close(&h);
}

int main(int argc, char **argv) {
  if (argc != 2)
    return 2;
  if (!strcmp(argv[1], "invalid-tricore")) {
    csh h = 0;
    if (cs_open(CS_ARCH_TRICORE, CS_MODE_TRICORE_162, &h))
      return 1;
    const unsigned invalid[] = {0, TRICORE_REG_ENDING, TRICORE_REG_ENDING + 1,
                                UINT16_MAX, UINT32_MAX};
    for (unsigned k = 0; k < sizeof(invalid) / sizeof(*invalid); k++)
      if (cs_reg_name(h, invalid[k]))
        return 1;
    cs_close(&h);
    return 0;
  }
  if (!strcmp(argv[1], "defaults"))
    defaults();
  else if (!strcmp(argv[1], "modes"))
    modes();
  else {
    unsigned a;
    uint32_t m;
    while (scanf("%u %" SCNx32, &a, &m) == 2) {
      if (!strcmp(argv[1], "decode"))
        decode_profiles(a, m);
      else
        profile(a, m, argv[1]);
    }
  }
  return ferror(stdin) || ferror(stdout);
}

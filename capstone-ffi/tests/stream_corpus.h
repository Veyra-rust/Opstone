// Shared public-ABI runner for fixed-size binary requests from
// stream_corpus.py.
static int run_stream_modes(cs_arch arch, const cs_mode *modes, size_t nmode, size_t detailed_modes,
                             void (*record)(csh, const cs_insn *)) {
  csh handles[32];
  cs_insn *slots[32];
  if (nmode > sizeof(handles) / sizeof(handles[0]))
    return EXIT_FAILURE;
  for (unsigned m = 0; m < nmode; ++m) {
    if (cs_open(arch, modes[m], &handles[m]))
      return EXIT_FAILURE;
    if (cs_option(handles[m], CS_OPT_DETAIL, m < detailed_modes ? CS_OPT_ON : CS_OPT_OFF))
      return EXIT_FAILURE;
    if (!(slots[m] = cs_malloc(handles[m])))
      return EXIT_FAILURE;
  }
  uint8_t query[36];
  while (fread(query, 1, sizeof query, stdin) == sizeof query) {
    unsigned m = query[0], flags = query[1];
    size_t length = query[2];
    if (m >= nmode || length > 32)
      return EXIT_FAILURE;
    const uint8_t *data = query + 4, *next = data;
    size_t remaining = length, limit = (flags & 2) ? 0 : 1, count = 0;
    uint64_t pc = (flags & 8) ? 0 : query[3] ? UINT64_MAX - 7 : 0x1000;
    if (cs_option(handles[m], CS_OPT_SKIPDATA,
                  flags & 4 ? CS_OPT_ON : CS_OPT_OFF))
      return EXIT_FAILURE;
    if (arch == CS_ARCH_PPC && cs_option(handles[m], CS_OPT_SYNTAX,
        flags & 16 ? CS_OPT_SYNTAX_NOREGNAME : CS_OPT_SYNTAX_DEFAULT))
      return EXIT_FAILURE;
    if (arch == CS_ARCH_ARM64 && cs_option(handles[m], CS_OPT_UNSIGNED,
        flags & 32 ? CS_OPT_ON : CS_OPT_OFF))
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
  for (unsigned m = 0; m < nmode; ++m) {
    cs_free(slots[m], 1);
    cs_close(&handles[m]);
  }
  return ferror(stdin) ? EXIT_FAILURE : EXIT_SUCCESS;
}

static inline int run_stream_corpus(cs_arch arch, const cs_mode *modes, size_t nmode,
                                    void (*record)(csh, const cs_insn *)) {
  return run_stream_modes(arch, modes, nmode, nmode, record);
}

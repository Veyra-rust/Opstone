/* Append allocator operation, arguments, and local pointer ID to the
 * instruction's existing callback digest. This header follows mix(). */
static uintptr_t trace_ptrs[128];
static unsigned trace_count, trace_events;
static void trace_value(uint64_t n) {
  for (unsigned i = 0; i < 8; ++i)
    mix((unsigned)(n >> (8 * i)));
}
static unsigned trace_id(const void *p) {
  if (p) {
    for (unsigned i = trace_count; i; --i)
      if (trace_ptrs[i - 1] == (uintptr_t)p)
        return i;
  }
  return 0;
}
static void *trace_add(void *p) {
  assert(trace_count < sizeof(trace_ptrs) / sizeof(*trace_ptrs));
  trace_ptrs[trace_count++] = (uintptr_t)p;
  return p;
}
static void *trace_alloc(size_t n) {
  ++trace_events;
  mix('M');
  trace_value(n);
  return trace_add(malloc(n));
}
static void *trace_zero(size_t n, size_t s) {
  ++trace_events;
  mix('C');
  trace_value(n);
  trace_value(s);
  return trace_add(calloc(n, s));
}
static void *trace_resize(void *p, size_t n) {
  ++trace_events;
  mix('R');
  trace_value(trace_id(p));
  trace_value(n);
  return trace_add(realloc(p, n));
}
static void trace_release(void *p) {
  ++trace_events;
  mix('F');
  trace_value(trace_id(p));
  free(p);
}

/* Portable workload for the benchmark text section. */
typedef unsigned u32;
typedef unsigned long long u64;
typedef unsigned long usize;

u64 fold_words(const u32 *values, usize count, u64 seed) {
  for (usize i = 0; i < count; ++i) {
    seed ^= values[i];
    seed = (seed << 13) | (seed >> 51);
    seed *= 0x109;
  }
  return seed;
}

unsigned search(const int *values, unsigned count, int needle) {
  unsigned lo = 0, hi = count;
  while (lo < hi) {
    unsigned mid = lo + ((hi - lo) >> 1);
    if (values[mid] < needle)
      lo = mid + 1;
    else
      hi = mid;
  }
  return lo;
}

void scale(float *restrict output, const float *restrict values, float k,
           usize count) {
  for (usize i = 0; i < count; ++i)
    output[i] = values[i] * k + 2.0f;
}

typedef u64 (*operation)(u64);
u64 fold_callback(const u64 *values, usize count, operation visit) {
  u64 result = 0;
  for (usize i = 0; i < count; ++i)
    result += visit(values[i]);
  return result;
}

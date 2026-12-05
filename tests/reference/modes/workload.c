typedef unsigned u32;

u32 checksum(const unsigned char *p, unsigned n) {
    u32 result = 0;
    for (unsigned i = 0; i < n; i++) result = (result << 5) - result + p[i];
    return result;
}

int lower_bound(const int *a, unsigned n, int key) {
    unsigned lo = 0;
    while (lo < n) {
        unsigned mid = lo + (n - lo) / 2;
        if (a[mid] < key) lo = mid + 1;
        else n = mid;
    }
    return lo;
}

int visit(int (*fn)(int), const int *p, unsigned n) {
    int value = 0;
    for (unsigned i = 0; i < n; i++) value += fn(p[i]);
    return value;
}

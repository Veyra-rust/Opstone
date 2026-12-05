// Read a raw corpus from stdin. Both versions link the identical client.
#include <capstone/capstone.h>
#include <stdio.h>
#include <stdint.h>
#include <stdlib.h>
#include <time.h>

int main(int argc, char **argv) {
    if (argc != 3 && argc != 4) return EXIT_FAILURE;
    unsigned arch = (unsigned)strtoul(argv[1], NULL, 0);
    unsigned rounds = (unsigned)strtoul(argv[2], NULL, 0);
    uint8_t bytes[65536];
    size_t length = fread(bytes, 1, sizeof(bytes), stdin);
    if (!length || fgetc(stdin) != EOF || !rounds) return EXIT_FAILURE;
    csh handle;
    cs_mode mode = (argc == 4) ? (cs_mode)strtoul(argv[3], NULL, 0) : 0;
    if (cs_open(arch, mode, &handle) || cs_option(handle, CS_OPT_DETAIL, CS_OPT_ON))
        return EXIT_FAILURE;
    cs_insn *i = cs_malloc(handle);
    if (!i) return EXIT_FAILURE;
    uint64_t count = 0, checksum = 0;
    clock_t start = clock();
    for (unsigned r=0; r<rounds; r++) {
        const uint8_t *next = bytes;
        size_t left = length;
        uint64_t pc = 0x1000;
        while (left && cs_disasm_iter(handle,&next,&left,&pc,i)) {
            count++;
            checksum += i->id + i->size + i->detail->groups_count;
            checksum += (unsigned char)i->mnemonic[0] + (unsigned char)i->op_str[0];
        }
        if (left) return EXIT_FAILURE;
    }
    double seconds=(double)(clock()-start) / CLOCKS_PER_SEC;
    printf("{\"iterations\":%llu,\"total_seconds\":%.9f,\"checksum\":%llu}\n",
           (unsigned long long)count,seconds,(unsigned long long)checksum);
    cs_free(i,1);
    cs_close(&handle);
}

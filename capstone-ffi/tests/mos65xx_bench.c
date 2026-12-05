// Compare decode and public text production through the stable iterator ABI.
#include <capstone/capstone.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <time.h>

// Indexed byte copy, carry propagation, counted branch, stack save/restore,
// indirect addressing, and return. Both engines traverse the bytes linearly.
static const uint8_t program[] = {
    0xa2,0x10, 0xa0,0x00, 0x18, 0xb9,0x00,0x20, 0x69,0x01, 0x99,0x00,0x21,
    0xc8, 0xca, 0xd0,0xf3, 0x48, 0xb1,0x12, 0x85,0x20, 0x68, 0x60
};

int main(int argc, char **argv) {
    if (argc != 2) return EXIT_FAILURE;
    int detail = atoi(argv[1]);
    csh handle = 0;
    if (cs_open(CS_ARCH_MOS65XX, CS_MODE_MOS65XX_6502, &handle) ||
        cs_option(handle, CS_OPT_DETAIL, detail ? CS_OPT_ON : CS_OPT_OFF))
        return EXIT_FAILURE;
    cs_insn *instruction = cs_malloc(handle);
    if (!instruction) return EXIT_FAILURE;
    for (int sample = 0; sample < 6; sample++) {
        unsigned count = 0;
        uint64_t checksum = 0;
        clock_t begin = clock();
        for (int i = 0; i < 30000; i++) {
            const uint8_t *next = program;
            size_t remaining = sizeof(program);
            uint64_t pc = 0x8000;
            while (cs_disasm_iter(handle, &next, &remaining, &pc, instruction)) {
                count++;
                checksum += instruction->id + instruction->size +
                            (unsigned char)instruction->mnemonic[0];
                if (detail) checksum += instruction->detail->mos65xx.op_count;
            }
            if (remaining) return EXIT_FAILURE;
        }
        double seconds = (double)(clock() - begin) / CLOCKS_PER_SEC;
        if (sample) printf("%u %.6f %.3f %" PRIu64 "\n",count,seconds,
                           count / seconds / 1e6,checksum);
    }
    cs_free(instruction, 1);
    cs_close(&handle);
}

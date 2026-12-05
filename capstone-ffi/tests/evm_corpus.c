#include <capstone/capstone.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

// The case key retains all inputs for both the allocating and iterator APIs.
static void check(csh h, cs_insn *slot, uint8_t opcode, int pattern, size_t len,
                  int streaming, uint64_t address) {
    uint8_t data[34] = {opcode};
    for (size_t i = 1; i < sizeof(data); i++)
        data[i] = pattern == 0 ? 0 : pattern == 1 ? 255 : (uint8_t)(i * 17);
    const uint8_t *next = data;
    uint64_t pc = address;
    size_t remaining = len;
    cs_insn *i = slot;
    printf("%02x,%d,%zu,%d,%" PRIx64, opcode, pattern, len, streaming, address);
    if (streaming) {
        if (!cs_disasm_iter(h, &next, &remaining, &pc, i)) {
            puts("|reject");
            return;
        }
    } else if (cs_disasm(h, data, len, pc, 1, &i) != 1) {
        puts("|reject");
        return;
    }
    printf("|accept|%u|%u|%s|%s|", i->id, i->size, i->mnemonic, i->op_str);
    for (size_t j = 0; j < i->size; j++) printf("%02x", i->bytes[j]);
    printf("|%u|%u|%u|", i->detail->evm.pop, i->detail->evm.push, i->detail->evm.fee);
    for (size_t j = 0; j < i->detail->groups_count; j++) {
        unsigned group = i->detail->groups[j];
        printf("%u=%s,", group, cs_group_name(h, group));
    }
    const char *name = cs_insn_name(h, i->id);
    printf("|%s|%zu|%zu|%" PRIx64 "\n", name ? name : "", (size_t)(next-data), remaining, pc);
    if (!streaming) cs_free(i,1);
}
int main(void) {
    csh h;
    if (cs_open(CS_ARCH_EVM,0,&h) || cs_option(h,CS_OPT_DETAIL,CS_OPT_ON)) return EXIT_FAILURE;
    cs_insn *slot = cs_malloc(h);
    if (!slot) return EXIT_FAILURE;
    for (unsigned opcode = 0; opcode < 256; opcode++) {
        for (int pattern = 0; pattern < 3; pattern++) {
            for (size_t n = 0; n <= 34; n++) {
                uint64_t address = pattern == 1 ? UINT64_MAX - 3 : 0x8000;
                check(h,slot,opcode,pattern,n,0,address);
                check(h,slot,opcode,pattern,n,1,address);
            }
        }
    }
    cs_free(slot,1);
    cs_close(&h);
}

// Public Capstone 5.0.9 client. One row per deterministic decode request.
#include <capstone/capstone.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

static void emit(csh handle, unsigned mode, unsigned syntax, unsigned reset,
                 const uint8_t *bytes, size_t size, uint64_t pc) {
    cs_insn *insn = NULL;
    printf("%u,%u,%u,%016" PRIx64 ",%zu,", mode, syntax, reset, pc, size);
    for (size_t i = 0; i < size; i++) printf("%02x", bytes[i]);
    if (!cs_disasm(handle, bytes, size, pc, 1, &insn)) {
        puts("|reject");
        return;
    }
    const cs_detail *detail = insn->detail;
    const cs_mos65xx *arch = &detail->mos65xx;
    printf("|accept|%u|%u|%s|%s|%u|%u|", insn->id, insn->size,
           insn->mnemonic, insn->op_str, arch->am, arch->modifies_flags);
    for (size_t i = 0; i < arch->op_count; i++) {
        const cs_mos65xx_op *op = &arch->operands[i];
        unsigned val = op->type == MOS65XX_OP_REG ? op->reg
                     : op->type == MOS65XX_OP_IMM ? op->imm : op->mem;
        printf("%u=%u,", op->type, val);
    }
    putchar('|');
    for (size_t i = 0; i < detail->groups_count; i++) printf("%u,",detail->groups[i]);
    putchar('|');
    for (size_t i = 0; i < detail->regs_read_count; i++) printf("%u,",detail->regs_read[i]);
    putchar('|');
    for (size_t i = 0; i < detail->regs_write_count; i++) printf("%u,",detail->regs_write[i]);
    putchar('|');
    for (unsigned type = MOS65XX_OP_REG; type <= MOS65XX_OP_MEM; type++) {
        int count = cs_op_count(handle, insn, type);
        printf("%d:", count);
        for (int j = 1; j <= count + 1; j++) printf("%d,", cs_op_index(handle, insn, type, j));
    }
    cs_regs read, written;
    uint8_t nr = 0, nw = 0;
    printf("|%u\n", cs_regs_access(handle, insn, read, &nr, written, &nw));
    cs_free(insn,1);
}

int main(void) {
    const unsigned modes[] = {0,2,4,8,16,32,64,96,110,126};
    const unsigned syntaxes[] = {CS_OPT_SYNTAX_DEFAULT, CS_OPT_SYNTAX_MOTOROLA};
    const uint8_t payloads[][3] = {{0,0,0},{0x7f,0xff,0x7f},
        {0x80,0,0x80},{0xff,0xff,0xff},{0x12,0x34,0x56}};
    const uint64_t addresses[] = {0,0x7fff,0xfffe,UINT64_MAX,0x12345678};
    for (size_t m = 0; m < sizeof(modes)/sizeof(modes[0]); m++) {
        for (size_t s = 0; s < sizeof(syntaxes)/sizeof(syntaxes[0]); s++) {
            csh handle;
            cs_err opened = cs_open(CS_ARCH_MOS65XX, modes[m], &handle);
            printf("%u,%u,open|%s|%u\n", modes[m], syntaxes[s],
                   opened == CS_ERR_OK ? "opened" : "mode_error", opened);
            // 5.0.9 rejects the base 65816 flag in its public cs_open mask.
            // Log the returned error even if the other library accepts it.
            if (modes[m] & CS_MODE_MOS65XX_65816) {
                if (opened == CS_ERR_OK) cs_close(&handle);
                continue;
            }
            if (opened != CS_ERR_OK) return EXIT_FAILURE;
            if (cs_option(handle, CS_OPT_DETAIL, CS_OPT_ON) != CS_ERR_OK ||
                cs_option(handle, CS_OPT_SYNTAX, syntaxes[s]) != CS_ERR_OK)
                return EXIT_FAILURE;
            for (unsigned opcode = 0; opcode < 256; opcode++) {
                for (size_t p = 0; p < sizeof(payloads)/sizeof(payloads[0]); p++) {
                    uint8_t bytes[] = {opcode,payloads[p][0],payloads[p][1],payloads[p][2]};
                    for (size_t n = 0; n <= sizeof(bytes); n++)
                        emit(handle,modes[m],syntaxes[s],0,bytes,n,addresses[p]);
                }
            }
            if (cs_option(handle, CS_OPT_MODE, 0) != CS_ERR_OK) return EXIT_FAILURE;
            for (unsigned opcode = 0; opcode < 256; opcode++) {
                uint8_t bytes[] = {opcode,0x12,0x34,0x56};
                emit(handle,modes[m],syntaxes[s],1,bytes,sizeof(bytes),0xfffd);
            }
            cs_close(&handle);
        }
    }
}

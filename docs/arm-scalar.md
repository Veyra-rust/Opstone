# Native AArch32 scalar detail

Opstone uses the Capstone 6 checkout at revision `3fac3cfada378a610c23c39cc027df449c27f5be` for native A32 and Thumb field comparisons. The scalar-field sweep compared 7,904 inputs. All 5,936 decoded records and 1,968 rejections matched, including text, operand types and values, access flags, register sets, condition, flow, direct targets, and writeback.

```sh
tools/modes/build-reference.sh /Volumes/owc/capstone
cargo build --locked --offline --release --example modes_probe
cargo test --locked --offline --test arm_scalar
python3 tools/modes/check_arm_scalar.py --strict
```

The sweep covers all A32 data-processing opcodes with legal register-controlled shift forms, all immediate counts of the four MOV shift aliases, every floating-point status-transfer selector and GPR in both directions across eight mode/profile combinations, the four A32 SRS/RFE address modes and two Thumb forms, LDM/STM register-list carets, and Advanced SIMD indexed multiply using D and Q destinations. The report and any per-field mismatches are written to `target/arm-scalar-coverage/`.

## Interpreting the native record

- A register-controlled A32 shift retains its count in `Operand::shift`. For `add r1, r4, r3, lsl r2`, the pinned register-read query returns R4 and R3. For the MOV alias `lsl r1, r3, r2`, the operand list also contains a separate R2 read. The formatter emits the count once.
- `Instruction::user_mode_registers` exposes the encoded LDM/STM S bit, printed as a caret after the register list. A load including PC can use this bit to restore the CPSR. Capstone 6 prints the caret while leaving its `arm.usermode` detail clear.
- For extended VMSR forms such as `vmsr fpscr_nzcvqc, r0`, Capstone 6 reports just the GPR in explicit operands. Opstone also exposes the printed status destination through `Instruction::implicit_status_destination`.
- Capstone’s A32 SRS operand record contains only the mode immediate. Its Thumb SRS record includes SP. Both print `sp!` for the update form and leave the writeback flag clear. An updating canonical A32 RFE reports a memory operand and writeback. The corresponding Thumb RFE reports a register operand, a PC write and return flow.
- Direct A32 BLX retains Opstone’s existing SP read and LR write. The pinned reference omits both from that opcode’s access query.

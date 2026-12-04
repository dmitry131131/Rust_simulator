; SMC starts at 0x0080. Write BRN r0, r0, r0, 1 as two 16-bit words.
; Expected: halt at pc = 0x0080.
    ADD r1, r0, r0, 0xC000
    ST r1, r0, r0, 0x0080
    ADD r1, r0, r0, 0x0001
    ST r1, r0, r0, 0x0082
    BRN r0, r0, r0, 0x0080

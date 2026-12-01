    ADD r1, r0, r0, 5

loop:
    ADD r2, r2, r1, 0
    SUB r1, r1, r0, 1
    CMP r3, r1, r0, NE
    BRN r0, r3, r0, loop

    BRN r0, r0, r0, 1
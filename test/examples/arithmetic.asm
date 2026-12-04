; Expected r2 = 0, r3 = 65529 (-7), r4 = 65533 (-3), r5 = 32764, r6 = 1.
    ADD r1, r0, r0, 0xFFFF
    ADD r2, r1, r0, 1
    SUB r3, r2, r0, 7
    DIV r4, r3, r0, 2
    DIVU r5, r3, r0, 2
    ADD r6, r0, r0, 10
    MODU r6, r6, r0, 3
    BRN r0, r0, r0, 1

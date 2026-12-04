; Expected r1 = 42 and r15 = 0x0008.
    BRN r15, r0, r0, set_value
    BRN r0, r0, r0, 1

set_value:
    ADD r1, r0, r0, 42
    BRN r0, r0, r15, 0

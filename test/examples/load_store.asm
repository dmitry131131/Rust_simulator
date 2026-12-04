; CDATA[0x0080] = 0x1234. DATA starts at 0x0100.
; Expected r1 = r2 = 0x1234.
    LD r1, r0, r0, 0x0080
    ST r1, r0, r0, 0x0100
    LD r2, r0, r0, 0x0100
    BRN r0, r0, r0, 1

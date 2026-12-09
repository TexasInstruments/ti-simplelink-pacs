MEMORY
{
  /* NOTE 1 K = 1 KiBi = 1024 bytes */
  /* Application is stored in and executes from internal flash.
     The last 96K (0x1E8000-0x1FFFFF) holds the HSM firmware. */
  FLASH (RX) : ORIGIN = 0x0, LENGTH = 0x200000 - 0x18000
  /* Customer Configuration Area (CCFG) */
  FLASH_CCFG (RX) : ORIGIN = 0x4E020000, LENGTH = 0x800
  /* Security Configuration Area (SCFG) - specific to cc274x_cc276x */
  FLASH_SCFG (RX) : ORIGIN = 0x4E040000, LENGTH = 0x400
  /* Full 288K: SRAM parity is off at reset */
  RAM : ORIGIN = 0x20000000, LENGTH = 288K
}

SECTIONS
{
    .ccfg :
    {
        KEEP(*(.ccfg));
    } > FLASH_CCFG

    .scfg :
    {
        KEEP(*(.scfg));
    } > FLASH_SCFG
}

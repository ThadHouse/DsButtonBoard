MEMORY {
    /* RP2040 boot ROM loads this 256-byte second-stage flash bootloader. */
    BOOT2 : ORIGIN = 0x10000000, LENGTH = 0x100

    /* Raspberry Pi Pico: 2 MiB external flash, excluding BOOT2. */
    FLASH : ORIGIN = 0x10000100, LENGTH = 2048K - 0x100

    /* RP2040: 256 KiB striped SRAM plus two 4 KiB scratch banks. */
    RAM : ORIGIN = 0x20000000, LENGTH = 264K
}

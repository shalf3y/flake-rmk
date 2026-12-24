/* nRF52840 with the Adafruit UF2 bootloader that ships on the XIAO */
MEMORY
{
  /* Starts after the 4K MBR and ends where RMK's storage begins (0xA0000) */
  FLASH : ORIGIN = 0x00001000, LENGTH = 636K
  RAM   : ORIGIN = 0x20000008, LENGTH = 255K
}

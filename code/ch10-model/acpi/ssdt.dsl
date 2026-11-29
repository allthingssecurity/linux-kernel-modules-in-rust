/*
 * One device for ch10_plat, the way firmware describes a platform
 * device that no bus can discover. run.sh hands the compiled table to
 * QEMU (-acpitable), and Linux makes a platform device LNUXC010:00.
 */
DefinitionBlock ("", "SSDT", 2, "KMOD", "CH10", 0x00000001)
{
    Scope (\_SB)
    {
        Device (KM10)
        {
            Name (_HID, "LNUXC010")
            Name (_UID, 1)
            Name (_STA, 0x0F)
        }
    }
}

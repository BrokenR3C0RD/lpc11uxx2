#[doc = "System control block"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Syscon {
    ptr: *mut u8,
}
unsafe impl Send for Syscon {}
unsafe impl Sync for Syscon {}
impl Syscon {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "System memory remap"]
    #[inline(always)]
    pub const fn sysmemremap(self) -> crate::common::Reg<regs::Sysmemremap, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x0usize) as _) }
    }
    #[doc = "Peripheral reset control"]
    #[inline(always)]
    pub const fn presetctrl(self) -> crate::common::Reg<regs::Presetctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x04usize) as _) }
    }
    #[doc = "System PLL control"]
    #[inline(always)]
    pub const fn syspllctrl(self) -> crate::common::Reg<regs::Syspllctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x08usize) as _) }
    }
    #[doc = "System PLL status"]
    #[inline(always)]
    pub const fn syspllstat(self) -> crate::common::Reg<regs::Syspllstat, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x0cusize) as _) }
    }
    #[doc = "USB PLL control"]
    #[inline(always)]
    pub const fn usbpllctrl(self) -> crate::common::Reg<regs::Usbpllctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x10usize) as _) }
    }
    #[doc = "USB PLL status"]
    #[inline(always)]
    pub const fn usbpllstat(self) -> crate::common::Reg<regs::Usbpllstat, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x14usize) as _) }
    }
    #[doc = "System oscillator control"]
    #[inline(always)]
    pub const fn sysoscctrl(self) -> crate::common::Reg<regs::Sysoscctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x20usize) as _) }
    }
    #[doc = "Watchdog oscillator control"]
    #[inline(always)]
    pub const fn wdtoscctrl(self) -> crate::common::Reg<regs::Wdtoscctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x24usize) as _) }
    }
    #[doc = "System reset status register"]
    #[inline(always)]
    pub const fn sysrststat(self) -> crate::common::Reg<regs::Sysrststat, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x30usize) as _) }
    }
    #[doc = "System PLL clock source select"]
    #[inline(always)]
    pub const fn syspllclksel(self) -> crate::common::Reg<regs::Syspllclksel, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x40usize) as _) }
    }
    #[doc = "System PLL clock source update enable"]
    #[inline(always)]
    pub const fn syspllclkuen(self) -> crate::common::Reg<regs::Syspllclkuen, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x44usize) as _) }
    }
    #[doc = "USB PLL clock source select"]
    #[inline(always)]
    pub const fn usbpllclksel(self) -> crate::common::Reg<regs::Usbpllclksel, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x48usize) as _) }
    }
    #[doc = "USB PLL clock source update enable"]
    #[inline(always)]
    pub const fn usbpllclkuen(self) -> crate::common::Reg<regs::Usbpllclkuen, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x4cusize) as _) }
    }
    #[doc = "Main clock source select"]
    #[inline(always)]
    pub const fn mainclksel(self) -> crate::common::Reg<regs::Mainclksel, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x70usize) as _) }
    }
    #[doc = "Main clock source update enable"]
    #[inline(always)]
    pub const fn mainclkuen(self) -> crate::common::Reg<regs::Mainclkuen, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x74usize) as _) }
    }
    #[doc = "System clock divider"]
    #[inline(always)]
    pub const fn sysahbclkdiv(self) -> crate::common::Reg<regs::Sysahbclkdiv, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x78usize) as _) }
    }
    #[doc = "System clock control"]
    #[inline(always)]
    pub const fn sysahbclkctrl(self) -> crate::common::Reg<regs::Sysahbclkctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x80usize) as _) }
    }
    #[doc = "SSP0 clock divider"]
    #[inline(always)]
    pub const fn ssp0clkdiv(self) -> crate::common::Reg<regs::Sspclkdiv, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x94usize) as _) }
    }
    #[doc = "UART clock divider"]
    #[inline(always)]
    pub const fn uartclkdiv(self) -> crate::common::Reg<regs::Uartclkdiv, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x98usize) as _) }
    }
    #[doc = "SSP1 clock divider"]
    #[inline(always)]
    pub const fn ssp1clkdiv(self) -> crate::common::Reg<regs::Sspclkdiv, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x9cusize) as _) }
    }
    #[doc = "USB clock source select"]
    #[inline(always)]
    pub const fn usbclksel(self) -> crate::common::Reg<regs::Usbclksel, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0xc0usize) as _) }
    }
    #[doc = "USB clock source update enable"]
    #[inline(always)]
    pub const fn usbclkuen(self) -> crate::common::Reg<regs::Usbclkuen, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0xc4usize) as _) }
    }
    #[doc = "USB clock source divider"]
    #[inline(always)]
    pub const fn usbclkdiv(self) -> crate::common::Reg<regs::Usbclkdiv, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0xc8usize) as _) }
    }
    #[doc = "CLKOUT clock source select"]
    #[inline(always)]
    pub const fn clkoutsel(self) -> crate::common::Reg<regs::Clkoutsel, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0xe0usize) as _) }
    }
    #[doc = "CLKOUT clock source update enable"]
    #[inline(always)]
    pub const fn clkoutuen(self) -> crate::common::Reg<regs::Clkoutuen, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0xe4usize) as _) }
    }
    #[doc = "CLKOUT clock divider"]
    #[inline(always)]
    pub const fn clkoutdiv(self) -> crate::common::Reg<regs::Clkoutdiv, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0xe8usize) as _) }
    }
    #[doc = "POR captured PIO status 0"]
    #[inline(always)]
    pub const fn pioporcap0(self) -> crate::common::Reg<regs::Pioporcap0, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x0100usize) as _) }
    }
    #[doc = "POR captured PIO status 1"]
    #[inline(always)]
    pub const fn pioporcap1(self) -> crate::common::Reg<regs::Pioporcap1, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x0104usize) as _) }
    }
    #[doc = "Brown-Out Detect"]
    #[inline(always)]
    pub const fn bodctrl(self) -> crate::common::Reg<regs::Bodctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x0150usize) as _) }
    }
    #[doc = "System tick counter calibration"]
    #[inline(always)]
    pub const fn systckcal(self) -> crate::common::Reg<regs::Systckcal, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x0154usize) as _) }
    }
    #[doc = "IQR delay. Allows trade-off between interrupt latency and determinism."]
    #[inline(always)]
    pub const fn irqlatency(self) -> crate::common::Reg<regs::Irqlatency, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x0170usize) as _) }
    }
    #[doc = "NMI Source Control"]
    #[inline(always)]
    pub const fn nmisrc(self) -> crate::common::Reg<regs::Nmisrc, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x0174usize) as _) }
    }
    #[doc = "GPIO Pin Interrupt Select register 0"]
    #[inline(always)]
    pub const fn pintsel(self, n: usize) -> crate::common::Reg<regs::Pintsel, crate::common::RW> {
        assert!(n < 8usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x0178usize + n * 4usize) as _) }
    }
    #[doc = "USB clock control"]
    #[inline(always)]
    pub const fn usbclkctrl(self) -> crate::common::Reg<regs::Usbclkctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x0198usize) as _) }
    }
    #[doc = "USB clock status"]
    #[inline(always)]
    pub const fn usbclkst(self) -> crate::common::Reg<regs::Usbclkst, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x019cusize) as _) }
    }
    #[doc = "Start logic 0 interrupt wake-up enable register 0"]
    #[inline(always)]
    pub const fn starterp0(self) -> crate::common::Reg<regs::Starterp0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x0204usize) as _) }
    }
    #[doc = "Start logic 1 interrupt wake-up enable register 1"]
    #[inline(always)]
    pub const fn starterp1(self) -> crate::common::Reg<regs::Starterp1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x0214usize) as _) }
    }
    #[doc = "Power-down states in deep-sleep mode"]
    #[inline(always)]
    pub const fn pdsleepcfg(self) -> crate::common::Reg<regs::Pdsleepcfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x0230usize) as _) }
    }
    #[doc = "Power-down states for wake-up from deep-sleep"]
    #[inline(always)]
    pub const fn pdawakecfg(self) -> crate::common::Reg<regs::Pdcfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x0234usize) as _) }
    }
    #[doc = "Power configuration register"]
    #[inline(always)]
    pub const fn pdruncfg(self) -> crate::common::Reg<regs::Pdcfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x0238usize) as _) }
    }
    #[doc = "Device ID"]
    #[inline(always)]
    pub const fn device_id(self) -> crate::common::Reg<u32, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x03f4usize) as _) }
    }
}
pub mod regs;
pub mod vals;

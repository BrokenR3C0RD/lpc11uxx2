#[doc = "Brown-Out Detect"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Bodctrl(pub u32);
impl Bodctrl {
    #[doc = "BOD reset level"]
    #[must_use]
    #[inline(always)]
    pub const fn bodrstlev(&self) -> super::vals::Bodrstlev {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::Bodrstlev::from_bits(val as u8)
    }
    #[doc = "BOD reset level"]
    #[inline(always)]
    pub const fn set_bodrstlev(&mut self, val: super::vals::Bodrstlev) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
    }
    #[doc = "BOD interrupt level"]
    #[must_use]
    #[inline(always)]
    pub const fn bodintval(&self) -> super::vals::Bodintval {
        let val = (self.0 >> 2usize) & 0x03;
        super::vals::Bodintval::from_bits(val as u8)
    }
    #[doc = "BOD interrupt level"]
    #[inline(always)]
    pub const fn set_bodintval(&mut self, val: super::vals::Bodintval) {
        self.0 = (self.0 & !(0x03 << 2usize)) | (((val.to_bits() as u32) & 0x03) << 2usize);
    }
    #[doc = "BOD reset enable"]
    #[must_use]
    #[inline(always)]
    pub const fn bodrstena(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "BOD reset enable"]
    #[inline(always)]
    pub const fn set_bodrstena(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
}
impl Default for Bodctrl {
    #[inline(always)]
    fn default() -> Bodctrl {
        Bodctrl(0)
    }
}
impl core::fmt::Debug for Bodctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Bodctrl")
            .field("bodrstlev", &self.bodrstlev())
            .field("bodintval", &self.bodintval())
            .field("bodrstena", &self.bodrstena())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Bodctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Bodctrl {{ bodrstlev: {:?}, bodintval: {:?}, bodrstena: {=bool:?} }}",
            self.bodrstlev(),
            self.bodintval(),
            self.bodrstena()
        )
    }
}
#[doc = "CLKOUT clock divider"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Clkoutdiv(pub u32);
impl Clkoutdiv {
    #[doc = "CLKOUT clock divider values 0: Disable CLKOUT clock divider. 1: Divide by 1. to 255: Divide by 255."]
    #[must_use]
    #[inline(always)]
    pub const fn div(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "CLKOUT clock divider values 0: Disable CLKOUT clock divider. 1: Divide by 1. to 255: Divide by 255."]
    #[inline(always)]
    pub const fn set_div(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
}
impl Default for Clkoutdiv {
    #[inline(always)]
    fn default() -> Clkoutdiv {
        Clkoutdiv(0)
    }
}
impl core::fmt::Debug for Clkoutdiv {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Clkoutdiv")
            .field("div", &self.div())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Clkoutdiv {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Clkoutdiv {{ div: {=u8:?} }}", self.div())
    }
}
#[doc = "CLKOUT clock source select"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Clkoutsel(pub u32);
impl Clkoutsel {
    #[doc = "CLKOUT clock source"]
    #[must_use]
    #[inline(always)]
    pub const fn sel(&self) -> super::vals::ClkoutselSel {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::ClkoutselSel::from_bits(val as u8)
    }
    #[doc = "CLKOUT clock source"]
    #[inline(always)]
    pub const fn set_sel(&mut self, val: super::vals::ClkoutselSel) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
    }
}
impl Default for Clkoutsel {
    #[inline(always)]
    fn default() -> Clkoutsel {
        Clkoutsel(0)
    }
}
impl core::fmt::Debug for Clkoutsel {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Clkoutsel")
            .field("sel", &self.sel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Clkoutsel {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Clkoutsel {{ sel: {:?} }}", self.sel())
    }
}
#[doc = "CLKOUT clock source update enable"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Clkoutuen(pub u32);
impl Clkoutuen {
    #[doc = "Enable CLKOUT clock source update"]
    #[must_use]
    #[inline(always)]
    pub const fn ena(&self) -> super::vals::UenEna {
        let val = (self.0 >> 0usize) & 0x01;
        super::vals::UenEna::from_bits(val as u8)
    }
    #[doc = "Enable CLKOUT clock source update"]
    #[inline(always)]
    pub const fn set_ena(&mut self, val: super::vals::UenEna) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
    }
}
impl Default for Clkoutuen {
    #[inline(always)]
    fn default() -> Clkoutuen {
        Clkoutuen(0)
    }
}
impl core::fmt::Debug for Clkoutuen {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Clkoutuen")
            .field("ena", &self.ena())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Clkoutuen {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Clkoutuen {{ ena: {:?} }}", self.ena())
    }
}
#[doc = "IQR delay. Allows trade-off between interrupt latency and determinism."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Irqlatency(pub u32);
impl Irqlatency {
    #[doc = "8-bit latency value"]
    #[must_use]
    #[inline(always)]
    pub const fn latency(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "8-bit latency value"]
    #[inline(always)]
    pub const fn set_latency(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
}
impl Default for Irqlatency {
    #[inline(always)]
    fn default() -> Irqlatency {
        Irqlatency(0)
    }
}
impl core::fmt::Debug for Irqlatency {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Irqlatency")
            .field("latency", &self.latency())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Irqlatency {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Irqlatency {{ latency: {=u8:?} }}", self.latency())
    }
}
#[doc = "Main clock source select"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mainclksel(pub u32);
impl Mainclksel {
    #[doc = "Clock source for main clock"]
    #[must_use]
    #[inline(always)]
    pub const fn sel(&self) -> super::vals::MainclkselSel {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::MainclkselSel::from_bits(val as u8)
    }
    #[doc = "Clock source for main clock"]
    #[inline(always)]
    pub const fn set_sel(&mut self, val: super::vals::MainclkselSel) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
    }
}
impl Default for Mainclksel {
    #[inline(always)]
    fn default() -> Mainclksel {
        Mainclksel(0)
    }
}
impl core::fmt::Debug for Mainclksel {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Mainclksel")
            .field("sel", &self.sel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Mainclksel {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Mainclksel {{ sel: {:?} }}", self.sel())
    }
}
#[doc = "Main clock source update enable"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mainclkuen(pub u32);
impl Mainclkuen {
    #[doc = "Enable main clock source update"]
    #[must_use]
    #[inline(always)]
    pub const fn ena(&self) -> super::vals::UenEna {
        let val = (self.0 >> 0usize) & 0x01;
        super::vals::UenEna::from_bits(val as u8)
    }
    #[doc = "Enable main clock source update"]
    #[inline(always)]
    pub const fn set_ena(&mut self, val: super::vals::UenEna) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
    }
}
impl Default for Mainclkuen {
    #[inline(always)]
    fn default() -> Mainclkuen {
        Mainclkuen(0)
    }
}
impl core::fmt::Debug for Mainclkuen {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Mainclkuen")
            .field("ena", &self.ena())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Mainclkuen {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Mainclkuen {{ ena: {:?} }}", self.ena())
    }
}
#[doc = "NMI Source Control"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Nmisrc(pub u32);
impl Nmisrc {
    #[doc = "The IRQ number of the interrupt that acts as the Non-Maskable Interrupt (NMI) if bit 31 is 1. See Table 58 for the list of interrupt sources and their IRQ numbers."]
    #[must_use]
    #[inline(always)]
    pub const fn irqno(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x1f;
        val as u8
    }
    #[doc = "The IRQ number of the interrupt that acts as the Non-Maskable Interrupt (NMI) if bit 31 is 1. See Table 58 for the list of interrupt sources and their IRQ numbers."]
    #[inline(always)]
    pub const fn set_irqno(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 0usize)) | (((val as u32) & 0x1f) << 0usize);
    }
    #[doc = "Write a 1 to this bit to enable the Non-Maskable Interrupt (NMI) source selected by bits 4:0."]
    #[must_use]
    #[inline(always)]
    pub const fn nmien(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Write a 1 to this bit to enable the Non-Maskable Interrupt (NMI) source selected by bits 4:0."]
    #[inline(always)]
    pub const fn set_nmien(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Nmisrc {
    #[inline(always)]
    fn default() -> Nmisrc {
        Nmisrc(0)
    }
}
impl core::fmt::Debug for Nmisrc {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Nmisrc")
            .field("irqno", &self.irqno())
            .field("nmien", &self.nmien())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Nmisrc {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Nmisrc {{ irqno: {=u8:?}, nmien: {=bool:?} }}",
            self.irqno(),
            self.nmien()
        )
    }
}
#[doc = "Power-down states for wake-up from deep-sleep"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pdcfg(pub u32);
impl Pdcfg {
    #[doc = "IRC oscillator output wake-up configuration"]
    #[must_use]
    #[inline(always)]
    pub const fn ircout_pd(&self) -> super::vals::PdCfg {
        let val = (self.0 >> 0usize) & 0x01;
        super::vals::PdCfg::from_bits(val as u8)
    }
    #[doc = "IRC oscillator output wake-up configuration"]
    #[inline(always)]
    pub const fn set_ircout_pd(&mut self, val: super::vals::PdCfg) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
    }
    #[doc = "IRC oscillator power-down wake-up configuration"]
    #[must_use]
    #[inline(always)]
    pub const fn irc_pd(&self) -> super::vals::PdCfg {
        let val = (self.0 >> 1usize) & 0x01;
        super::vals::PdCfg::from_bits(val as u8)
    }
    #[doc = "IRC oscillator power-down wake-up configuration"]
    #[inline(always)]
    pub const fn set_irc_pd(&mut self, val: super::vals::PdCfg) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val.to_bits() as u32) & 0x01) << 1usize);
    }
    #[doc = "Flash wake-up configuration"]
    #[must_use]
    #[inline(always)]
    pub const fn flash_pd(&self) -> super::vals::PdCfg {
        let val = (self.0 >> 2usize) & 0x01;
        super::vals::PdCfg::from_bits(val as u8)
    }
    #[doc = "Flash wake-up configuration"]
    #[inline(always)]
    pub const fn set_flash_pd(&mut self, val: super::vals::PdCfg) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val.to_bits() as u32) & 0x01) << 2usize);
    }
    #[doc = "BOD wake-up configuration"]
    #[must_use]
    #[inline(always)]
    pub const fn bod_pd(&self) -> super::vals::PdCfg {
        let val = (self.0 >> 3usize) & 0x01;
        super::vals::PdCfg::from_bits(val as u8)
    }
    #[doc = "BOD wake-up configuration"]
    #[inline(always)]
    pub const fn set_bod_pd(&mut self, val: super::vals::PdCfg) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val.to_bits() as u32) & 0x01) << 3usize);
    }
    #[doc = "ADC wake-up configuration"]
    #[must_use]
    #[inline(always)]
    pub const fn adc_pd(&self) -> super::vals::PdCfg {
        let val = (self.0 >> 4usize) & 0x01;
        super::vals::PdCfg::from_bits(val as u8)
    }
    #[doc = "ADC wake-up configuration"]
    #[inline(always)]
    pub const fn set_adc_pd(&mut self, val: super::vals::PdCfg) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val.to_bits() as u32) & 0x01) << 4usize);
    }
    #[doc = "Crystal oscillator wake-up configuration"]
    #[must_use]
    #[inline(always)]
    pub const fn sysosc_pd(&self) -> super::vals::PdCfg {
        let val = (self.0 >> 5usize) & 0x01;
        super::vals::PdCfg::from_bits(val as u8)
    }
    #[doc = "Crystal oscillator wake-up configuration"]
    #[inline(always)]
    pub const fn set_sysosc_pd(&mut self, val: super::vals::PdCfg) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val.to_bits() as u32) & 0x01) << 5usize);
    }
    #[doc = "Watchdog oscillator wake-up configuration"]
    #[must_use]
    #[inline(always)]
    pub const fn wdtosc_pd(&self) -> super::vals::PdCfg {
        let val = (self.0 >> 6usize) & 0x01;
        super::vals::PdCfg::from_bits(val as u8)
    }
    #[doc = "Watchdog oscillator wake-up configuration"]
    #[inline(always)]
    pub const fn set_wdtosc_pd(&mut self, val: super::vals::PdCfg) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val.to_bits() as u32) & 0x01) << 6usize);
    }
    #[doc = "System PLL wake-up configuration"]
    #[must_use]
    #[inline(always)]
    pub const fn syspll_pd(&self) -> super::vals::PdCfg {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::PdCfg::from_bits(val as u8)
    }
    #[doc = "System PLL wake-up configuration"]
    #[inline(always)]
    pub const fn set_syspll_pd(&mut self, val: super::vals::PdCfg) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "USB PLL wake-up configuration"]
    #[must_use]
    #[inline(always)]
    pub const fn usbpll_pd(&self) -> super::vals::PdCfg {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::PdCfg::from_bits(val as u8)
    }
    #[doc = "USB PLL wake-up configuration"]
    #[inline(always)]
    pub const fn set_usbpll_pd(&mut self, val: super::vals::PdCfg) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "USB transceiver wake-up configuration"]
    #[must_use]
    #[inline(always)]
    pub const fn usbpad_pd(&self) -> super::vals::PdCfg {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::PdCfg::from_bits(val as u8)
    }
    #[doc = "USB transceiver wake-up configuration"]
    #[inline(always)]
    pub const fn set_usbpad_pd(&mut self, val: super::vals::PdCfg) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pdcfg {
    #[inline(always)]
    fn default() -> Pdcfg {
        Pdcfg(0)
    }
}
impl core::fmt::Debug for Pdcfg {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pdcfg")
            .field("ircout_pd", &self.ircout_pd())
            .field("irc_pd", &self.irc_pd())
            .field("flash_pd", &self.flash_pd())
            .field("bod_pd", &self.bod_pd())
            .field("adc_pd", &self.adc_pd())
            .field("sysosc_pd", &self.sysosc_pd())
            .field("wdtosc_pd", &self.wdtosc_pd())
            .field("syspll_pd", &self.syspll_pd())
            .field("usbpll_pd", &self.usbpll_pd())
            .field("usbpad_pd", &self.usbpad_pd())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pdcfg {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pdcfg {{ ircout_pd: {:?}, irc_pd: {:?}, flash_pd: {:?}, bod_pd: {:?}, adc_pd: {:?}, sysosc_pd: {:?}, wdtosc_pd: {:?}, syspll_pd: {:?}, usbpll_pd: {:?}, usbpad_pd: {:?} }}",
            self.ircout_pd(),
            self.irc_pd(),
            self.flash_pd(),
            self.bod_pd(),
            self.adc_pd(),
            self.sysosc_pd(),
            self.wdtosc_pd(),
            self.syspll_pd(),
            self.usbpll_pd(),
            self.usbpad_pd()
        )
    }
}
#[doc = "Power-down states in deep-sleep mode"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pdsleepcfg(pub u32);
impl Pdsleepcfg {
    #[doc = "BOD power-down control for Deep-sleep and Power-down mode"]
    #[must_use]
    #[inline(always)]
    pub const fn bod_pd(&self) -> super::vals::PdCfg {
        let val = (self.0 >> 3usize) & 0x01;
        super::vals::PdCfg::from_bits(val as u8)
    }
    #[doc = "BOD power-down control for Deep-sleep and Power-down mode"]
    #[inline(always)]
    pub const fn set_bod_pd(&mut self, val: super::vals::PdCfg) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val.to_bits() as u32) & 0x01) << 3usize);
    }
    #[doc = "Watchdog oscillator power-down control for Deep-sleep and Power-down mode"]
    #[must_use]
    #[inline(always)]
    pub const fn wdtosc_pd(&self) -> super::vals::PdCfg {
        let val = (self.0 >> 6usize) & 0x01;
        super::vals::PdCfg::from_bits(val as u8)
    }
    #[doc = "Watchdog oscillator power-down control for Deep-sleep and Power-down mode"]
    #[inline(always)]
    pub const fn set_wdtosc_pd(&mut self, val: super::vals::PdCfg) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val.to_bits() as u32) & 0x01) << 6usize);
    }
}
impl Default for Pdsleepcfg {
    #[inline(always)]
    fn default() -> Pdsleepcfg {
        Pdsleepcfg(0)
    }
}
impl core::fmt::Debug for Pdsleepcfg {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pdsleepcfg")
            .field("bod_pd", &self.bod_pd())
            .field("wdtosc_pd", &self.wdtosc_pd())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pdsleepcfg {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pdsleepcfg {{ bod_pd: {:?}, wdtosc_pd: {:?} }}",
            self.bod_pd(),
            self.wdtosc_pd()
        )
    }
}
#[doc = "GPIO Pin Interrupt Select register 0"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pintsel(pub u32);
impl Pintsel {
    #[doc = "Pin number select for pin interrupt. (PIO0_0 to PIO0_23 correspond to numbers 0 to 23 and PIO1_0 to PIO1_31 correspond to numbers 24 to 55)."]
    #[must_use]
    #[inline(always)]
    pub const fn intpin(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x3f;
        val as u8
    }
    #[doc = "Pin number select for pin interrupt. (PIO0_0 to PIO0_23 correspond to numbers 0 to 23 and PIO1_0 to PIO1_31 correspond to numbers 24 to 55)."]
    #[inline(always)]
    pub const fn set_intpin(&mut self, val: u8) {
        self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
    }
}
impl Default for Pintsel {
    #[inline(always)]
    fn default() -> Pintsel {
        Pintsel(0)
    }
}
impl core::fmt::Debug for Pintsel {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pintsel")
            .field("intpin", &self.intpin())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pintsel {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Pintsel {{ intpin: {=u8:?} }}", self.intpin())
    }
}
#[doc = "POR captured PIO status 0"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pioporcap0(pub u32);
impl Pioporcap0 {
    #[doc = "State of PIO0_23 through PIO0_0 at power-on reset."]
    #[must_use]
    #[inline(always)]
    pub const fn pio(&self, n: usize) -> bool {
        assert!(n < 24usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "State of PIO0_23 through PIO0_0 at power-on reset."]
    #[inline(always)]
    pub const fn set_pio(&mut self, n: usize, val: bool) {
        assert!(n < 24usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Pioporcap0 {
    #[inline(always)]
    fn default() -> Pioporcap0 {
        Pioporcap0(0)
    }
}
impl core::fmt::Debug for Pioporcap0 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pioporcap0")
            .field("pio[0]", &self.pio(0usize))
            .field("pio[1]", &self.pio(1usize))
            .field("pio[2]", &self.pio(2usize))
            .field("pio[3]", &self.pio(3usize))
            .field("pio[4]", &self.pio(4usize))
            .field("pio[5]", &self.pio(5usize))
            .field("pio[6]", &self.pio(6usize))
            .field("pio[7]", &self.pio(7usize))
            .field("pio[8]", &self.pio(8usize))
            .field("pio[9]", &self.pio(9usize))
            .field("pio[10]", &self.pio(10usize))
            .field("pio[11]", &self.pio(11usize))
            .field("pio[12]", &self.pio(12usize))
            .field("pio[13]", &self.pio(13usize))
            .field("pio[14]", &self.pio(14usize))
            .field("pio[15]", &self.pio(15usize))
            .field("pio[16]", &self.pio(16usize))
            .field("pio[17]", &self.pio(17usize))
            .field("pio[18]", &self.pio(18usize))
            .field("pio[19]", &self.pio(19usize))
            .field("pio[20]", &self.pio(20usize))
            .field("pio[21]", &self.pio(21usize))
            .field("pio[22]", &self.pio(22usize))
            .field("pio[23]", &self.pio(23usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pioporcap0 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pioporcap0 {{ pio[0]: {=bool:?}, pio[1]: {=bool:?}, pio[2]: {=bool:?}, pio[3]: {=bool:?}, pio[4]: {=bool:?}, pio[5]: {=bool:?}, pio[6]: {=bool:?}, pio[7]: {=bool:?}, pio[8]: {=bool:?}, pio[9]: {=bool:?}, pio[10]: {=bool:?}, pio[11]: {=bool:?}, pio[12]: {=bool:?}, pio[13]: {=bool:?}, pio[14]: {=bool:?}, pio[15]: {=bool:?}, pio[16]: {=bool:?}, pio[17]: {=bool:?}, pio[18]: {=bool:?}, pio[19]: {=bool:?}, pio[20]: {=bool:?}, pio[21]: {=bool:?}, pio[22]: {=bool:?}, pio[23]: {=bool:?} }}",
            self.pio(0usize),
            self.pio(1usize),
            self.pio(2usize),
            self.pio(3usize),
            self.pio(4usize),
            self.pio(5usize),
            self.pio(6usize),
            self.pio(7usize),
            self.pio(8usize),
            self.pio(9usize),
            self.pio(10usize),
            self.pio(11usize),
            self.pio(12usize),
            self.pio(13usize),
            self.pio(14usize),
            self.pio(15usize),
            self.pio(16usize),
            self.pio(17usize),
            self.pio(18usize),
            self.pio(19usize),
            self.pio(20usize),
            self.pio(21usize),
            self.pio(22usize),
            self.pio(23usize)
        )
    }
}
#[doc = "POR captured PIO status 1"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pioporcap1(pub u32);
impl Pioporcap1 {
    #[doc = "State of PIO1_31 through PIO0_0 at power-on reset."]
    #[must_use]
    #[inline(always)]
    pub const fn pio(&self, n: usize) -> bool {
        assert!(n < 32usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "State of PIO1_31 through PIO0_0 at power-on reset."]
    #[inline(always)]
    pub const fn set_pio(&mut self, n: usize, val: bool) {
        assert!(n < 32usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Pioporcap1 {
    #[inline(always)]
    fn default() -> Pioporcap1 {
        Pioporcap1(0)
    }
}
impl core::fmt::Debug for Pioporcap1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pioporcap1")
            .field("pio[0]", &self.pio(0usize))
            .field("pio[1]", &self.pio(1usize))
            .field("pio[2]", &self.pio(2usize))
            .field("pio[3]", &self.pio(3usize))
            .field("pio[4]", &self.pio(4usize))
            .field("pio[5]", &self.pio(5usize))
            .field("pio[6]", &self.pio(6usize))
            .field("pio[7]", &self.pio(7usize))
            .field("pio[8]", &self.pio(8usize))
            .field("pio[9]", &self.pio(9usize))
            .field("pio[10]", &self.pio(10usize))
            .field("pio[11]", &self.pio(11usize))
            .field("pio[12]", &self.pio(12usize))
            .field("pio[13]", &self.pio(13usize))
            .field("pio[14]", &self.pio(14usize))
            .field("pio[15]", &self.pio(15usize))
            .field("pio[16]", &self.pio(16usize))
            .field("pio[17]", &self.pio(17usize))
            .field("pio[18]", &self.pio(18usize))
            .field("pio[19]", &self.pio(19usize))
            .field("pio[20]", &self.pio(20usize))
            .field("pio[21]", &self.pio(21usize))
            .field("pio[22]", &self.pio(22usize))
            .field("pio[23]", &self.pio(23usize))
            .field("pio[24]", &self.pio(24usize))
            .field("pio[25]", &self.pio(25usize))
            .field("pio[26]", &self.pio(26usize))
            .field("pio[27]", &self.pio(27usize))
            .field("pio[28]", &self.pio(28usize))
            .field("pio[29]", &self.pio(29usize))
            .field("pio[30]", &self.pio(30usize))
            .field("pio[31]", &self.pio(31usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pioporcap1 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pioporcap1 {{ pio[0]: {=bool:?}, pio[1]: {=bool:?}, pio[2]: {=bool:?}, pio[3]: {=bool:?}, pio[4]: {=bool:?}, pio[5]: {=bool:?}, pio[6]: {=bool:?}, pio[7]: {=bool:?}, pio[8]: {=bool:?}, pio[9]: {=bool:?}, pio[10]: {=bool:?}, pio[11]: {=bool:?}, pio[12]: {=bool:?}, pio[13]: {=bool:?}, pio[14]: {=bool:?}, pio[15]: {=bool:?}, pio[16]: {=bool:?}, pio[17]: {=bool:?}, pio[18]: {=bool:?}, pio[19]: {=bool:?}, pio[20]: {=bool:?}, pio[21]: {=bool:?}, pio[22]: {=bool:?}, pio[23]: {=bool:?}, pio[24]: {=bool:?}, pio[25]: {=bool:?}, pio[26]: {=bool:?}, pio[27]: {=bool:?}, pio[28]: {=bool:?}, pio[29]: {=bool:?}, pio[30]: {=bool:?}, pio[31]: {=bool:?} }}",
            self.pio(0usize),
            self.pio(1usize),
            self.pio(2usize),
            self.pio(3usize),
            self.pio(4usize),
            self.pio(5usize),
            self.pio(6usize),
            self.pio(7usize),
            self.pio(8usize),
            self.pio(9usize),
            self.pio(10usize),
            self.pio(11usize),
            self.pio(12usize),
            self.pio(13usize),
            self.pio(14usize),
            self.pio(15usize),
            self.pio(16usize),
            self.pio(17usize),
            self.pio(18usize),
            self.pio(19usize),
            self.pio(20usize),
            self.pio(21usize),
            self.pio(22usize),
            self.pio(23usize),
            self.pio(24usize),
            self.pio(25usize),
            self.pio(26usize),
            self.pio(27usize),
            self.pio(28usize),
            self.pio(29usize),
            self.pio(30usize),
            self.pio(31usize)
        )
    }
}
#[doc = "Peripheral reset control"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Presetctrl(pub u32);
impl Presetctrl {
    #[doc = "SSP0 reset control"]
    #[must_use]
    #[inline(always)]
    pub const fn ssp0_rst_n(&self) -> super::vals::RstN {
        let val = (self.0 >> 0usize) & 0x01;
        super::vals::RstN::from_bits(val as u8)
    }
    #[doc = "SSP0 reset control"]
    #[inline(always)]
    pub const fn set_ssp0_rst_n(&mut self, val: super::vals::RstN) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
    }
    #[doc = "I2C reset control"]
    #[must_use]
    #[inline(always)]
    pub const fn i2c_rst_n(&self) -> super::vals::RstN {
        let val = (self.0 >> 1usize) & 0x01;
        super::vals::RstN::from_bits(val as u8)
    }
    #[doc = "I2C reset control"]
    #[inline(always)]
    pub const fn set_i2c_rst_n(&mut self, val: super::vals::RstN) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val.to_bits() as u32) & 0x01) << 1usize);
    }
    #[doc = "SSP1 reset control"]
    #[must_use]
    #[inline(always)]
    pub const fn ssp1_rst_n(&self) -> super::vals::RstN {
        let val = (self.0 >> 2usize) & 0x01;
        super::vals::RstN::from_bits(val as u8)
    }
    #[doc = "SSP1 reset control"]
    #[inline(always)]
    pub const fn set_ssp1_rst_n(&mut self, val: super::vals::RstN) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val.to_bits() as u32) & 0x01) << 2usize);
    }
}
impl Default for Presetctrl {
    #[inline(always)]
    fn default() -> Presetctrl {
        Presetctrl(0)
    }
}
impl core::fmt::Debug for Presetctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Presetctrl")
            .field("ssp0_rst_n", &self.ssp0_rst_n())
            .field("i2c_rst_n", &self.i2c_rst_n())
            .field("ssp1_rst_n", &self.ssp1_rst_n())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Presetctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Presetctrl {{ ssp0_rst_n: {:?}, i2c_rst_n: {:?}, ssp1_rst_n: {:?} }}",
            self.ssp0_rst_n(),
            self.i2c_rst_n(),
            self.ssp1_rst_n()
        )
    }
}
#[doc = "SSP0 clock divider"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sspclkdiv(pub u32);
impl Sspclkdiv {
    #[doc = "SPI0_PCLK clock divider values. 0: System clock disabled. 1: Divide by 1. to 255: Divide by 255."]
    #[must_use]
    #[inline(always)]
    pub const fn div(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "SPI0_PCLK clock divider values. 0: System clock disabled. 1: Divide by 1. to 255: Divide by 255."]
    #[inline(always)]
    pub const fn set_div(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
}
impl Default for Sspclkdiv {
    #[inline(always)]
    fn default() -> Sspclkdiv {
        Sspclkdiv(0)
    }
}
impl core::fmt::Debug for Sspclkdiv {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sspclkdiv")
            .field("div", &self.div())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sspclkdiv {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Sspclkdiv {{ div: {=u8:?} }}", self.div())
    }
}
#[doc = "Start logic 0 interrupt wake-up enable register 0"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Starterp0(pub u32);
impl Starterp0 {
    #[doc = "Pin interrupt 0 wake-up"]
    #[must_use]
    #[inline(always)]
    pub const fn pint(&self, n: usize) -> bool {
        assert!(n < 8usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Pin interrupt 0 wake-up"]
    #[inline(always)]
    pub const fn set_pint(&mut self, n: usize, val: bool) {
        assert!(n < 8usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Starterp0 {
    #[inline(always)]
    fn default() -> Starterp0 {
        Starterp0(0)
    }
}
impl core::fmt::Debug for Starterp0 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Starterp0")
            .field("pint[0]", &self.pint(0usize))
            .field("pint[1]", &self.pint(1usize))
            .field("pint[2]", &self.pint(2usize))
            .field("pint[3]", &self.pint(3usize))
            .field("pint[4]", &self.pint(4usize))
            .field("pint[5]", &self.pint(5usize))
            .field("pint[6]", &self.pint(6usize))
            .field("pint[7]", &self.pint(7usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Starterp0 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Starterp0 {{ pint[0]: {=bool:?}, pint[1]: {=bool:?}, pint[2]: {=bool:?}, pint[3]: {=bool:?}, pint[4]: {=bool:?}, pint[5]: {=bool:?}, pint[6]: {=bool:?}, pint[7]: {=bool:?} }}",
            self.pint(0usize),
            self.pint(1usize),
            self.pint(2usize),
            self.pint(3usize),
            self.pint(4usize),
            self.pint(5usize),
            self.pint(6usize),
            self.pint(7usize)
        )
    }
}
#[doc = "Start logic 1 interrupt wake-up enable register 1"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Starterp1(pub u32);
impl Starterp1 {
    #[doc = "WWDT interrupt wake-up"]
    #[must_use]
    #[inline(always)]
    pub const fn wwdtint(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "WWDT interrupt wake-up"]
    #[inline(always)]
    pub const fn set_wwdtint(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Brown Out Detect (BOD) interrupt wake-up"]
    #[must_use]
    #[inline(always)]
    pub const fn bodint(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Brown Out Detect (BOD) interrupt wake-up"]
    #[inline(always)]
    pub const fn set_bodint(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "USB need_clock signal wake-up"]
    #[must_use]
    #[inline(always)]
    pub const fn usb_wakeup(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "USB need_clock signal wake-up"]
    #[inline(always)]
    pub const fn set_usb_wakeup(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "GPIO GROUP0 interrupt wake-up"]
    #[must_use]
    #[inline(always)]
    pub const fn gpioint0(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "GPIO GROUP0 interrupt wake-up"]
    #[inline(always)]
    pub const fn set_gpioint0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "GPIO GROUP1 interrupt wake-up"]
    #[must_use]
    #[inline(always)]
    pub const fn gpioint1(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "GPIO GROUP1 interrupt wake-up"]
    #[inline(always)]
    pub const fn set_gpioint1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
}
impl Default for Starterp1 {
    #[inline(always)]
    fn default() -> Starterp1 {
        Starterp1(0)
    }
}
impl core::fmt::Debug for Starterp1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Starterp1")
            .field("wwdtint", &self.wwdtint())
            .field("bodint", &self.bodint())
            .field("usb_wakeup", &self.usb_wakeup())
            .field("gpioint0", &self.gpioint0())
            .field("gpioint1", &self.gpioint1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Starterp1 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Starterp1 {{ wwdtint: {=bool:?}, bodint: {=bool:?}, usb_wakeup: {=bool:?}, gpioint0: {=bool:?}, gpioint1: {=bool:?} }}",
            self.wwdtint(),
            self.bodint(),
            self.usb_wakeup(),
            self.gpioint0(),
            self.gpioint1()
        )
    }
}
#[doc = "System clock control"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sysahbclkctrl(pub u32);
impl Sysahbclkctrl {
    #[doc = "Enables clock for ROM."]
    #[must_use]
    #[inline(always)]
    pub const fn rom(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Enables clock for ROM."]
    #[inline(always)]
    pub const fn set_rom(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Enables clock for RAM."]
    #[must_use]
    #[inline(always)]
    pub const fn ram0(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Enables clock for RAM."]
    #[inline(always)]
    pub const fn set_ram0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Enables clock for flash register interface."]
    #[must_use]
    #[inline(always)]
    pub const fn flashreg(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Enables clock for flash register interface."]
    #[inline(always)]
    pub const fn set_flashreg(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Enables clock for flash array access."]
    #[must_use]
    #[inline(always)]
    pub const fn flasharray(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Enables clock for flash array access."]
    #[inline(always)]
    pub const fn set_flasharray(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Enables clock for I2C."]
    #[must_use]
    #[inline(always)]
    pub const fn i2c(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Enables clock for I2C."]
    #[inline(always)]
    pub const fn set_i2c(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Enables clock for GPIO port registers."]
    #[must_use]
    #[inline(always)]
    pub const fn gpio(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Enables clock for GPIO port registers."]
    #[inline(always)]
    pub const fn set_gpio(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Enables clock for 16-bit counter/timer 0."]
    #[must_use]
    #[inline(always)]
    pub const fn ct16b(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 7usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Enables clock for 16-bit counter/timer 0."]
    #[inline(always)]
    pub const fn set_ct16b(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 7usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Enables clock for 32-bit counter/timer 0."]
    #[must_use]
    #[inline(always)]
    pub const fn ct32b(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 9usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Enables clock for 32-bit counter/timer 0."]
    #[inline(always)]
    pub const fn set_ct32b(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 9usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Enables clock for SSP0."]
    #[must_use]
    #[inline(always)]
    pub const fn ssp(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 11usize + n * 7usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Enables clock for SSP0."]
    #[inline(always)]
    pub const fn set_ssp(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 11usize + n * 7usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Enables clock for UART."]
    #[must_use]
    #[inline(always)]
    pub const fn usart(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Enables clock for UART."]
    #[inline(always)]
    pub const fn set_usart(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Enables clock for ADC."]
    #[must_use]
    #[inline(always)]
    pub const fn adc(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Enables clock for ADC."]
    #[inline(always)]
    pub const fn set_adc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Enables clock to the USB register interface."]
    #[must_use]
    #[inline(always)]
    pub const fn usb(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Enables clock to the USB register interface."]
    #[inline(always)]
    pub const fn set_usb(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Enables clock for WWDT."]
    #[must_use]
    #[inline(always)]
    pub const fn wwdt(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "Enables clock for WWDT."]
    #[inline(always)]
    pub const fn set_wwdt(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "Enables clock for I/O configuration block."]
    #[must_use]
    #[inline(always)]
    pub const fn iocon(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Enables clock for I/O configuration block."]
    #[inline(always)]
    pub const fn set_iocon(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Enables clock to GPIO Pin interrupts register interface."]
    #[must_use]
    #[inline(always)]
    pub const fn pint(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "Enables clock to GPIO Pin interrupts register interface."]
    #[inline(always)]
    pub const fn set_pint(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "Enables clock to GPIO GROUP0 interrupt register interface."]
    #[must_use]
    #[inline(always)]
    pub const fn groupint(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 23usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Enables clock to GPIO GROUP0 interrupt register interface."]
    #[inline(always)]
    pub const fn set_groupint(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 23usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Enables SRAM1 block at address 0x2000 0000. See Section 3.1 for availability of this bit."]
    #[must_use]
    #[inline(always)]
    pub const fn ram1(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "Enables SRAM1 block at address 0x2000 0000. See Section 3.1 for availability of this bit."]
    #[inline(always)]
    pub const fn set_ram1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "Enables USB SRAM block at address 0x2000 4000."]
    #[must_use]
    #[inline(always)]
    pub const fn usbram(&self) -> bool {
        let val = (self.0 >> 27usize) & 0x01;
        val != 0
    }
    #[doc = "Enables USB SRAM block at address 0x2000 4000."]
    #[inline(always)]
    pub const fn set_usbram(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
    }
}
impl Default for Sysahbclkctrl {
    #[inline(always)]
    fn default() -> Sysahbclkctrl {
        Sysahbclkctrl(0)
    }
}
impl core::fmt::Debug for Sysahbclkctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sysahbclkctrl")
            .field("rom", &self.rom())
            .field("ram0", &self.ram0())
            .field("flashreg", &self.flashreg())
            .field("flasharray", &self.flasharray())
            .field("i2c", &self.i2c())
            .field("gpio", &self.gpio())
            .field("ct16b[0]", &self.ct16b(0usize))
            .field("ct16b[1]", &self.ct16b(1usize))
            .field("ct32b[0]", &self.ct32b(0usize))
            .field("ct32b[1]", &self.ct32b(1usize))
            .field("ssp[0]", &self.ssp(0usize))
            .field("ssp[1]", &self.ssp(1usize))
            .field("usart", &self.usart())
            .field("adc", &self.adc())
            .field("usb", &self.usb())
            .field("wwdt", &self.wwdt())
            .field("iocon", &self.iocon())
            .field("pint", &self.pint())
            .field("groupint[0]", &self.groupint(0usize))
            .field("groupint[1]", &self.groupint(1usize))
            .field("ram1", &self.ram1())
            .field("usbram", &self.usbram())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sysahbclkctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Sysahbclkctrl {{ rom: {=bool:?}, ram0: {=bool:?}, flashreg: {=bool:?}, flasharray: {=bool:?}, i2c: {=bool:?}, gpio: {=bool:?}, ct16b[0]: {=bool:?}, ct16b[1]: {=bool:?}, ct32b[0]: {=bool:?}, ct32b[1]: {=bool:?}, ssp[0]: {=bool:?}, ssp[1]: {=bool:?}, usart: {=bool:?}, adc: {=bool:?}, usb: {=bool:?}, wwdt: {=bool:?}, iocon: {=bool:?}, pint: {=bool:?}, groupint[0]: {=bool:?}, groupint[1]: {=bool:?}, ram1: {=bool:?}, usbram: {=bool:?} }}",
            self.rom(),
            self.ram0(),
            self.flashreg(),
            self.flasharray(),
            self.i2c(),
            self.gpio(),
            self.ct16b(0usize),
            self.ct16b(1usize),
            self.ct32b(0usize),
            self.ct32b(1usize),
            self.ssp(0usize),
            self.ssp(1usize),
            self.usart(),
            self.adc(),
            self.usb(),
            self.wwdt(),
            self.iocon(),
            self.pint(),
            self.groupint(0usize),
            self.groupint(1usize),
            self.ram1(),
            self.usbram()
        )
    }
}
#[doc = "System clock divider"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sysahbclkdiv(pub u32);
impl Sysahbclkdiv {
    #[doc = "System AHB clock divider values 0: System clock disabled. 1: Divide by 1. to 255: Divide by 255."]
    #[must_use]
    #[inline(always)]
    pub const fn div(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "System AHB clock divider values 0: System clock disabled. 1: Divide by 1. to 255: Divide by 255."]
    #[inline(always)]
    pub const fn set_div(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
}
impl Default for Sysahbclkdiv {
    #[inline(always)]
    fn default() -> Sysahbclkdiv {
        Sysahbclkdiv(0)
    }
}
impl core::fmt::Debug for Sysahbclkdiv {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sysahbclkdiv")
            .field("div", &self.div())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sysahbclkdiv {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Sysahbclkdiv {{ div: {=u8:?} }}", self.div())
    }
}
#[doc = "System memory remap"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sysmemremap(pub u32);
impl Sysmemremap {
    #[doc = "System memory remap. Value 0x3 is reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn map(&self) -> super::vals::Map {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::Map::from_bits(val as u8)
    }
    #[doc = "System memory remap. Value 0x3 is reserved."]
    #[inline(always)]
    pub const fn set_map(&mut self, val: super::vals::Map) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
    }
}
impl Default for Sysmemremap {
    #[inline(always)]
    fn default() -> Sysmemremap {
        Sysmemremap(0)
    }
}
impl core::fmt::Debug for Sysmemremap {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sysmemremap")
            .field("map", &self.map())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sysmemremap {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Sysmemremap {{ map: {:?} }}", self.map())
    }
}
#[doc = "System oscillator control"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sysoscctrl(pub u32);
impl Sysoscctrl {
    #[doc = "Bypass system oscillator"]
    #[must_use]
    #[inline(always)]
    pub const fn bypass(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Bypass system oscillator"]
    #[inline(always)]
    pub const fn set_bypass(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Determines frequency range for Low-power oscillator."]
    #[must_use]
    #[inline(always)]
    pub const fn freqrange(&self) -> super::vals::Freqrange {
        let val = (self.0 >> 1usize) & 0x01;
        super::vals::Freqrange::from_bits(val as u8)
    }
    #[doc = "Determines frequency range for Low-power oscillator."]
    #[inline(always)]
    pub const fn set_freqrange(&mut self, val: super::vals::Freqrange) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val.to_bits() as u32) & 0x01) << 1usize);
    }
}
impl Default for Sysoscctrl {
    #[inline(always)]
    fn default() -> Sysoscctrl {
        Sysoscctrl(0)
    }
}
impl core::fmt::Debug for Sysoscctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sysoscctrl")
            .field("bypass", &self.bypass())
            .field("freqrange", &self.freqrange())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sysoscctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Sysoscctrl {{ bypass: {=bool:?}, freqrange: {:?} }}",
            self.bypass(),
            self.freqrange()
        )
    }
}
#[doc = "System PLL clock source select"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Syspllclksel(pub u32);
impl Syspllclksel {
    #[doc = "System PLL clock source"]
    #[must_use]
    #[inline(always)]
    pub const fn sel(&self) -> super::vals::PllclkselSel {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::PllclkselSel::from_bits(val as u8)
    }
    #[doc = "System PLL clock source"]
    #[inline(always)]
    pub const fn set_sel(&mut self, val: super::vals::PllclkselSel) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
    }
}
impl Default for Syspllclksel {
    #[inline(always)]
    fn default() -> Syspllclksel {
        Syspllclksel(0)
    }
}
impl core::fmt::Debug for Syspllclksel {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Syspllclksel")
            .field("sel", &self.sel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Syspllclksel {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Syspllclksel {{ sel: {:?} }}", self.sel())
    }
}
#[doc = "System PLL clock source update enable"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Syspllclkuen(pub u32);
impl Syspllclkuen {
    #[doc = "Enable system PLL clock source update"]
    #[must_use]
    #[inline(always)]
    pub const fn ena(&self) -> super::vals::UenEna {
        let val = (self.0 >> 0usize) & 0x01;
        super::vals::UenEna::from_bits(val as u8)
    }
    #[doc = "Enable system PLL clock source update"]
    #[inline(always)]
    pub const fn set_ena(&mut self, val: super::vals::UenEna) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
    }
}
impl Default for Syspllclkuen {
    #[inline(always)]
    fn default() -> Syspllclkuen {
        Syspllclkuen(0)
    }
}
impl core::fmt::Debug for Syspllclkuen {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Syspllclkuen")
            .field("ena", &self.ena())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Syspllclkuen {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Syspllclkuen {{ ena: {:?} }}", self.ena())
    }
}
#[doc = "System PLL control"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Syspllctrl(pub u32);
impl Syspllctrl {
    #[doc = "Feedback divider value. The division value M is the programmed MSEL value + 1. 00000: Division ratio M = 1 to 11111: Division ratio M = 32"]
    #[must_use]
    #[inline(always)]
    pub const fn msel(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x1f;
        val as u8
    }
    #[doc = "Feedback divider value. The division value M is the programmed MSEL value + 1. 00000: Division ratio M = 1 to 11111: Division ratio M = 32"]
    #[inline(always)]
    pub const fn set_msel(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 0usize)) | (((val as u32) & 0x1f) << 0usize);
    }
    #[doc = "Post divider ratio P. The division ratio is 2 x P."]
    #[must_use]
    #[inline(always)]
    pub const fn psel(&self) -> super::vals::PllctrlPsel {
        let val = (self.0 >> 5usize) & 0x03;
        super::vals::PllctrlPsel::from_bits(val as u8)
    }
    #[doc = "Post divider ratio P. The division ratio is 2 x P."]
    #[inline(always)]
    pub const fn set_psel(&mut self, val: super::vals::PllctrlPsel) {
        self.0 = (self.0 & !(0x03 << 5usize)) | (((val.to_bits() as u32) & 0x03) << 5usize);
    }
}
impl Default for Syspllctrl {
    #[inline(always)]
    fn default() -> Syspllctrl {
        Syspllctrl(0)
    }
}
impl core::fmt::Debug for Syspllctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Syspllctrl")
            .field("msel", &self.msel())
            .field("psel", &self.psel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Syspllctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Syspllctrl {{ msel: {=u8:?}, psel: {:?} }}",
            self.msel(),
            self.psel()
        )
    }
}
#[doc = "System PLL status"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Syspllstat(pub u32);
impl Syspllstat {
    #[doc = "PLL lock status"]
    #[must_use]
    #[inline(always)]
    pub const fn lock(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "PLL lock status"]
    #[inline(always)]
    pub const fn set_lock(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
}
impl Default for Syspllstat {
    #[inline(always)]
    fn default() -> Syspllstat {
        Syspllstat(0)
    }
}
impl core::fmt::Debug for Syspllstat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Syspllstat")
            .field("lock", &self.lock())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Syspllstat {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Syspllstat {{ lock: {=bool:?} }}", self.lock())
    }
}
#[doc = "System reset status register"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sysrststat(pub u32);
impl Sysrststat {
    #[doc = "POR reset status"]
    #[must_use]
    #[inline(always)]
    pub const fn por(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "POR reset status"]
    #[inline(always)]
    pub const fn set_por(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "External reset status"]
    #[must_use]
    #[inline(always)]
    pub const fn extrst(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "External reset status"]
    #[inline(always)]
    pub const fn set_extrst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Status of the Watchdog reset"]
    #[must_use]
    #[inline(always)]
    pub const fn wdt(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Status of the Watchdog reset"]
    #[inline(always)]
    pub const fn set_wdt(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Status of the Brown-out detect reset"]
    #[must_use]
    #[inline(always)]
    pub const fn bod(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Status of the Brown-out detect reset"]
    #[inline(always)]
    pub const fn set_bod(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Status of the software system reset"]
    #[must_use]
    #[inline(always)]
    pub const fn sysrst(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Status of the software system reset"]
    #[inline(always)]
    pub const fn set_sysrst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
}
impl Default for Sysrststat {
    #[inline(always)]
    fn default() -> Sysrststat {
        Sysrststat(0)
    }
}
impl core::fmt::Debug for Sysrststat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sysrststat")
            .field("por", &self.por())
            .field("extrst", &self.extrst())
            .field("wdt", &self.wdt())
            .field("bod", &self.bod())
            .field("sysrst", &self.sysrst())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sysrststat {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Sysrststat {{ por: {=bool:?}, extrst: {=bool:?}, wdt: {=bool:?}, bod: {=bool:?}, sysrst: {=bool:?} }}",
            self.por(),
            self.extrst(),
            self.wdt(),
            self.bod(),
            self.sysrst()
        )
    }
}
#[doc = "System tick counter calibration"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Systckcal(pub u32);
impl Systckcal {
    #[doc = "System tick timer calibration value"]
    #[must_use]
    #[inline(always)]
    pub const fn cal(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x03ff_ffff;
        val as u32
    }
    #[doc = "System tick timer calibration value"]
    #[inline(always)]
    pub const fn set_cal(&mut self, val: u32) {
        self.0 = (self.0 & !(0x03ff_ffff << 0usize)) | (((val as u32) & 0x03ff_ffff) << 0usize);
    }
}
impl Default for Systckcal {
    #[inline(always)]
    fn default() -> Systckcal {
        Systckcal(0)
    }
}
impl core::fmt::Debug for Systckcal {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Systckcal")
            .field("cal", &self.cal())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Systckcal {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Systckcal {{ cal: {=u32:?} }}", self.cal())
    }
}
#[doc = "UART clock divider"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Uartclkdiv(pub u32);
impl Uartclkdiv {
    #[doc = "UART_PCLK clock divider values 0: Disable UART_PCLK. 1: Divide by 1. to 255: Divide by 255."]
    #[must_use]
    #[inline(always)]
    pub const fn div(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "UART_PCLK clock divider values 0: Disable UART_PCLK. 1: Divide by 1. to 255: Divide by 255."]
    #[inline(always)]
    pub const fn set_div(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
}
impl Default for Uartclkdiv {
    #[inline(always)]
    fn default() -> Uartclkdiv {
        Uartclkdiv(0)
    }
}
impl core::fmt::Debug for Uartclkdiv {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Uartclkdiv")
            .field("div", &self.div())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Uartclkdiv {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Uartclkdiv {{ div: {=u8:?} }}", self.div())
    }
}
#[doc = "USB clock control"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Usbclkctrl(pub u32);
impl Usbclkctrl {
    #[doc = "USB need_clock signal control"]
    #[must_use]
    #[inline(always)]
    pub const fn ap_clk(&self) -> super::vals::ApClk {
        let val = (self.0 >> 0usize) & 0x01;
        super::vals::ApClk::from_bits(val as u8)
    }
    #[doc = "USB need_clock signal control"]
    #[inline(always)]
    pub const fn set_ap_clk(&mut self, val: super::vals::ApClk) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
    }
    #[doc = "USB need_clock polarity for triggering the USB wake-up interrupt"]
    #[must_use]
    #[inline(always)]
    pub const fn pol_clk(&self) -> super::vals::PolClk {
        let val = (self.0 >> 1usize) & 0x01;
        super::vals::PolClk::from_bits(val as u8)
    }
    #[doc = "USB need_clock polarity for triggering the USB wake-up interrupt"]
    #[inline(always)]
    pub const fn set_pol_clk(&mut self, val: super::vals::PolClk) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val.to_bits() as u32) & 0x01) << 1usize);
    }
}
impl Default for Usbclkctrl {
    #[inline(always)]
    fn default() -> Usbclkctrl {
        Usbclkctrl(0)
    }
}
impl core::fmt::Debug for Usbclkctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Usbclkctrl")
            .field("ap_clk", &self.ap_clk())
            .field("pol_clk", &self.pol_clk())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Usbclkctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Usbclkctrl {{ ap_clk: {:?}, pol_clk: {:?} }}",
            self.ap_clk(),
            self.pol_clk()
        )
    }
}
#[doc = "USB clock source divider"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Usbclkdiv(pub u32);
impl Usbclkdiv {
    #[doc = "USB clock divider values 0: Disable USB clock. 1: Divide by 1. to 255: Divide by 255."]
    #[must_use]
    #[inline(always)]
    pub const fn div(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "USB clock divider values 0: Disable USB clock. 1: Divide by 1. to 255: Divide by 255."]
    #[inline(always)]
    pub const fn set_div(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
}
impl Default for Usbclkdiv {
    #[inline(always)]
    fn default() -> Usbclkdiv {
        Usbclkdiv(0)
    }
}
impl core::fmt::Debug for Usbclkdiv {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Usbclkdiv")
            .field("div", &self.div())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Usbclkdiv {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Usbclkdiv {{ div: {=u8:?} }}", self.div())
    }
}
#[doc = "USB clock source select"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Usbclksel(pub u32);
impl Usbclksel {
    #[doc = "USB clock source. Values 0x2 and 0x3 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn sel(&self) -> super::vals::UsbclkselSel {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::UsbclkselSel::from_bits(val as u8)
    }
    #[doc = "USB clock source. Values 0x2 and 0x3 are reserved."]
    #[inline(always)]
    pub const fn set_sel(&mut self, val: super::vals::UsbclkselSel) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
    }
}
impl Default for Usbclksel {
    #[inline(always)]
    fn default() -> Usbclksel {
        Usbclksel(0)
    }
}
impl core::fmt::Debug for Usbclksel {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Usbclksel")
            .field("sel", &self.sel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Usbclksel {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Usbclksel {{ sel: {:?} }}", self.sel())
    }
}
#[doc = "USB clock status"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Usbclkst(pub u32);
impl Usbclkst {
    #[doc = "USB need_clock signal status"]
    #[must_use]
    #[inline(always)]
    pub const fn need_clkst(&self) -> super::vals::NeedClkst {
        let val = (self.0 >> 0usize) & 0x01;
        super::vals::NeedClkst::from_bits(val as u8)
    }
    #[doc = "USB need_clock signal status"]
    #[inline(always)]
    pub const fn set_need_clkst(&mut self, val: super::vals::NeedClkst) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
    }
}
impl Default for Usbclkst {
    #[inline(always)]
    fn default() -> Usbclkst {
        Usbclkst(0)
    }
}
impl core::fmt::Debug for Usbclkst {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Usbclkst")
            .field("need_clkst", &self.need_clkst())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Usbclkst {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Usbclkst {{ need_clkst: {:?} }}", self.need_clkst())
    }
}
#[doc = "USB clock source update enable"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Usbclkuen(pub u32);
impl Usbclkuen {
    #[doc = "Enable USB clock source update"]
    #[must_use]
    #[inline(always)]
    pub const fn ena(&self) -> super::vals::UenEna {
        let val = (self.0 >> 0usize) & 0x01;
        super::vals::UenEna::from_bits(val as u8)
    }
    #[doc = "Enable USB clock source update"]
    #[inline(always)]
    pub const fn set_ena(&mut self, val: super::vals::UenEna) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
    }
}
impl Default for Usbclkuen {
    #[inline(always)]
    fn default() -> Usbclkuen {
        Usbclkuen(0)
    }
}
impl core::fmt::Debug for Usbclkuen {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Usbclkuen")
            .field("ena", &self.ena())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Usbclkuen {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Usbclkuen {{ ena: {:?} }}", self.ena())
    }
}
#[doc = "USB PLL clock source select"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Usbpllclksel(pub u32);
impl Usbpllclksel {
    #[doc = "USB PLL clock source"]
    #[must_use]
    #[inline(always)]
    pub const fn sel(&self) -> super::vals::PllclkselSel {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::PllclkselSel::from_bits(val as u8)
    }
    #[doc = "USB PLL clock source"]
    #[inline(always)]
    pub const fn set_sel(&mut self, val: super::vals::PllclkselSel) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
    }
}
impl Default for Usbpllclksel {
    #[inline(always)]
    fn default() -> Usbpllclksel {
        Usbpllclksel(0)
    }
}
impl core::fmt::Debug for Usbpllclksel {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Usbpllclksel")
            .field("sel", &self.sel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Usbpllclksel {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Usbpllclksel {{ sel: {:?} }}", self.sel())
    }
}
#[doc = "USB PLL clock source update enable"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Usbpllclkuen(pub u32);
impl Usbpllclkuen {
    #[doc = "Enable USB PLL clock source update"]
    #[must_use]
    #[inline(always)]
    pub const fn ena(&self) -> super::vals::UenEna {
        let val = (self.0 >> 0usize) & 0x01;
        super::vals::UenEna::from_bits(val as u8)
    }
    #[doc = "Enable USB PLL clock source update"]
    #[inline(always)]
    pub const fn set_ena(&mut self, val: super::vals::UenEna) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
    }
}
impl Default for Usbpllclkuen {
    #[inline(always)]
    fn default() -> Usbpllclkuen {
        Usbpllclkuen(0)
    }
}
impl core::fmt::Debug for Usbpllclkuen {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Usbpllclkuen")
            .field("ena", &self.ena())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Usbpllclkuen {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Usbpllclkuen {{ ena: {:?} }}", self.ena())
    }
}
#[doc = "USB PLL control"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Usbpllctrl(pub u32);
impl Usbpllctrl {
    #[doc = "Feedback divider value. The division value M is the programmed MSEL value + 1. 00000: Division ratio M = 1 to 11111: Division ratio M = 32"]
    #[must_use]
    #[inline(always)]
    pub const fn msel(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x1f;
        val as u8
    }
    #[doc = "Feedback divider value. The division value M is the programmed MSEL value + 1. 00000: Division ratio M = 1 to 11111: Division ratio M = 32"]
    #[inline(always)]
    pub const fn set_msel(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 0usize)) | (((val as u32) & 0x1f) << 0usize);
    }
    #[doc = "Post divider ratio P. The division ratio is 2 x P."]
    #[must_use]
    #[inline(always)]
    pub const fn psel(&self) -> super::vals::PllctrlPsel {
        let val = (self.0 >> 5usize) & 0x03;
        super::vals::PllctrlPsel::from_bits(val as u8)
    }
    #[doc = "Post divider ratio P. The division ratio is 2 x P."]
    #[inline(always)]
    pub const fn set_psel(&mut self, val: super::vals::PllctrlPsel) {
        self.0 = (self.0 & !(0x03 << 5usize)) | (((val.to_bits() as u32) & 0x03) << 5usize);
    }
}
impl Default for Usbpllctrl {
    #[inline(always)]
    fn default() -> Usbpllctrl {
        Usbpllctrl(0)
    }
}
impl core::fmt::Debug for Usbpllctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Usbpllctrl")
            .field("msel", &self.msel())
            .field("psel", &self.psel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Usbpllctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Usbpllctrl {{ msel: {=u8:?}, psel: {:?} }}",
            self.msel(),
            self.psel()
        )
    }
}
#[doc = "USB PLL status"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Usbpllstat(pub u32);
impl Usbpllstat {
    #[doc = "PLL lock status"]
    #[must_use]
    #[inline(always)]
    pub const fn lock(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "PLL lock status"]
    #[inline(always)]
    pub const fn set_lock(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
}
impl Default for Usbpllstat {
    #[inline(always)]
    fn default() -> Usbpllstat {
        Usbpllstat(0)
    }
}
impl core::fmt::Debug for Usbpllstat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Usbpllstat")
            .field("lock", &self.lock())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Usbpllstat {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Usbpllstat {{ lock: {=bool:?} }}", self.lock())
    }
}
#[doc = "Watchdog oscillator control"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Wdtoscctrl(pub u32);
impl Wdtoscctrl {
    #[doc = "Select divider for Fclkana. wdt_osc_clk = Fclkana/ (2 x (1 + DIVSEL)) 00000: 2 x (1 + DIVSEL) = 2 00001: 2 x (1 + DIVSEL) = 4 to 11111: 2 x (1 + DIVSEL) = 64"]
    #[must_use]
    #[inline(always)]
    pub const fn divsel(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x1f;
        val as u8
    }
    #[doc = "Select divider for Fclkana. wdt_osc_clk = Fclkana/ (2 x (1 + DIVSEL)) 00000: 2 x (1 + DIVSEL) = 2 00001: 2 x (1 + DIVSEL) = 4 to 11111: 2 x (1 + DIVSEL) = 64"]
    #[inline(always)]
    pub const fn set_divsel(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 0usize)) | (((val as u32) & 0x1f) << 0usize);
    }
    #[doc = "Select watchdog oscillator analog output frequency (Fclkana)."]
    #[must_use]
    #[inline(always)]
    pub const fn freqsel(&self) -> super::vals::Freqsel {
        let val = (self.0 >> 5usize) & 0x0f;
        super::vals::Freqsel::from_bits(val as u8)
    }
    #[doc = "Select watchdog oscillator analog output frequency (Fclkana)."]
    #[inline(always)]
    pub const fn set_freqsel(&mut self, val: super::vals::Freqsel) {
        self.0 = (self.0 & !(0x0f << 5usize)) | (((val.to_bits() as u32) & 0x0f) << 5usize);
    }
}
impl Default for Wdtoscctrl {
    #[inline(always)]
    fn default() -> Wdtoscctrl {
        Wdtoscctrl(0)
    }
}
impl core::fmt::Debug for Wdtoscctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Wdtoscctrl")
            .field("divsel", &self.divsel())
            .field("freqsel", &self.freqsel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Wdtoscctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Wdtoscctrl {{ divsel: {=u8:?}, freqsel: {:?} }}",
            self.divsel(),
            self.freqsel()
        )
    }
}

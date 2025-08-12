#[doc = "General purpose register 4"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Gpreg4(pub u32);
impl Gpreg4 {
    #[doc = "WAKEUP pin hysteresis enable"]
    #[must_use]
    #[inline(always)]
    pub const fn wakeuphys(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "WAKEUP pin hysteresis enable"]
    #[inline(always)]
    pub const fn set_wakeuphys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "Data retained during Deep power-down mode."]
    #[must_use]
    #[inline(always)]
    pub const fn gpdata(&self) -> u32 {
        let val = (self.0 >> 11usize) & 0x001f_ffff;
        val as u32
    }
    #[doc = "Data retained during Deep power-down mode."]
    #[inline(always)]
    pub const fn set_gpdata(&mut self, val: u32) {
        self.0 = (self.0 & !(0x001f_ffff << 11usize)) | (((val as u32) & 0x001f_ffff) << 11usize);
    }
}
impl Default for Gpreg4 {
    #[inline(always)]
    fn default() -> Gpreg4 {
        Gpreg4(0)
    }
}
impl core::fmt::Debug for Gpreg4 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Gpreg4")
            .field("wakeuphys", &self.wakeuphys())
            .field("gpdata", &self.gpdata())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Gpreg4 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Gpreg4 {{ wakeuphys: {=bool:?}, gpdata: {=u32:?} }}",
            self.wakeuphys(),
            self.gpdata()
        )
    }
}
#[doc = "Power control register"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pcon(pub u32);
impl Pcon {
    #[doc = "Power mode"]
    #[must_use]
    #[inline(always)]
    pub const fn pm(&self) -> super::vals::Pm {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::Pm::from_bits(val as u8)
    }
    #[doc = "Power mode"]
    #[inline(always)]
    pub const fn set_pm(&mut self, val: super::vals::Pm) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "A 1 in this bit prevents entry to Deep power-down mode when 0x3 is written to the PM field above, the SLEEPDEEP bit is set, and a WFI is executed. Execution continues after the WFI if this bit is 1. This bit is cleared only by power-on reset, so writing a one to this bit locks the part in a mode in which Deep power-down mode is blocked."]
    #[must_use]
    #[inline(always)]
    pub const fn nodpd(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "A 1 in this bit prevents entry to Deep power-down mode when 0x3 is written to the PM field above, the SLEEPDEEP bit is set, and a WFI is executed. Execution continues after the WFI if this bit is 1. This bit is cleared only by power-on reset, so writing a one to this bit locks the part in a mode in which Deep power-down mode is blocked."]
    #[inline(always)]
    pub const fn set_nodpd(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Sleep mode flag"]
    #[must_use]
    #[inline(always)]
    pub const fn sleepflag(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Sleep mode flag"]
    #[inline(always)]
    pub const fn set_sleepflag(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Deep power-down flag"]
    #[must_use]
    #[inline(always)]
    pub const fn dpdflag(&self) -> super::vals::Dpdflag {
        let val = (self.0 >> 11usize) & 0x01;
        super::vals::Dpdflag::from_bits(val as u8)
    }
    #[doc = "Deep power-down flag"]
    #[inline(always)]
    pub const fn set_dpdflag(&mut self, val: super::vals::Dpdflag) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
    }
}
impl Default for Pcon {
    #[inline(always)]
    fn default() -> Pcon {
        Pcon(0)
    }
}
impl core::fmt::Debug for Pcon {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pcon")
            .field("pm", &self.pm())
            .field("nodpd", &self.nodpd())
            .field("sleepflag", &self.sleepflag())
            .field("dpdflag", &self.dpdflag())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pcon {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pcon {{ pm: {:?}, nodpd: {=bool:?}, sleepflag: {=bool:?}, dpdflag: {:?} }}",
            self.pm(),
            self.nodpd(),
            self.sleepflag(),
            self.dpdflag()
        )
    }
}

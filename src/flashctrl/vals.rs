#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Flashtim {
    #[doc = "1 system clock flash access time (for system clock frequencies of up to 20 MHz)."]
    _1 = 0x0,
    #[doc = "2 system clocks flash access time (for system clock frequencies of up to 40 MHz)."]
    _2 = 0x01,
    #[doc = "3 system clocks flash access time (for system clock frequencies of up to 50 MHz)."]
    _3 = 0x02,
    _RESERVED_3 = 0x03,
}
impl Flashtim {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Flashtim {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Flashtim {
    #[inline(always)]
    fn from(val: u8) -> Flashtim {
        Flashtim::from_bits(val)
    }
}
impl From<Flashtim> for u8 {
    #[inline(always)]
    fn from(val: Flashtim) -> u8 {
        Flashtim::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum SigStart {
    #[doc = "Signature generation is stopped"]
    STOPPED = 0x0,
    #[doc = "Initiate signature generation"]
    STARTED = 0x01,
}
impl SigStart {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> SigStart {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for SigStart {
    #[inline(always)]
    fn from(val: u8) -> SigStart {
        SigStart::from_bits(val)
    }
}
impl From<SigStart> for u8 {
    #[inline(always)]
    fn from(val: SigStart) -> u8 {
        SigStart::to_bits(val)
    }
}

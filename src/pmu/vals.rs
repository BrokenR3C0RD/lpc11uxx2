#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Dpdflag {
    #[doc = "Read: Deep power-down mode not entered. Write: No effect."]
    DPNOTENTERED = 0x0,
    #[doc = "Read: Deep power-down mode entered. Write: Clear the Deep power-down flag."]
    DPENTERED = 0x01,
}
impl Dpdflag {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Dpdflag {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Dpdflag {
    #[inline(always)]
    fn from(val: u8) -> Dpdflag {
        Dpdflag::from_bits(val)
    }
}
impl From<Dpdflag> for u8 {
    #[inline(always)]
    fn from(val: Dpdflag) -> u8 {
        Dpdflag::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pm {
    #[doc = "Default. The part is in active or sleep mode."]
    DEFAULT = 0x0,
    #[doc = "ARM WFI will enter Deep-sleep mode."]
    DEEPSLEEP = 0x01,
    #[doc = "ARM WFI will enter Power-down mode."]
    POWERDOWN = 0x02,
    #[doc = "ARM WFI will enter Deep-power down mode (ARM Cortex-M0 core powered-down)."]
    DEEPPOWERDOWN = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl Pm {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pm {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pm {
    #[inline(always)]
    fn from(val: u8) -> Pm {
        Pm::from_bits(val)
    }
}
impl From<Pm> for u8 {
    #[inline(always)]
    fn from(val: Pm) -> u8 {
        Pm::to_bits(val)
    }
}

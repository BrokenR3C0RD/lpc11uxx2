#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Cen {
    #[doc = "The counters are disabled."]
    THE_COUNTERS_ARE_DIS = 0x0,
    #[doc = "The Timer Counter and Prescale Counter are enabled for counting."]
    THE_TIMER_COUNTER_AN = 0x01,
}
impl Cen {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Cen {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Cen {
    #[inline(always)]
    fn from(val: u8) -> Cen {
        Cen::from_bits(val)
    }
}
impl From<Cen> for u8 {
    #[inline(always)]
    fn from(val: Cen) -> u8 {
        Cen::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Cis {
    #[doc = "CT16B0_CAP0."]
    CAP0 = 0x0,
    _RESERVED_1 = 0x01,
    #[doc = "CT16B0_CAP1."]
    CAP1 = 0x02,
    _RESERVED_3 = 0x03,
}
impl Cis {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Cis {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Cis {
    #[inline(always)]
    fn from(val: u8) -> Cis {
        Cis::from_bits(val)
    }
}
impl From<Cis> for u8 {
    #[inline(always)]
    fn from(val: Cis) -> u8 {
        Cis::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Crst {
    #[doc = "Do nothing."]
    DO_NOTHING = 0x0,
    #[doc = "The Timer Counter and the Prescale Counter are synchronously reset on the next positive edge of PCLK. The counters remain reset until TCR\\[1\\] is returned to zero."]
    THE_TIMER_COUNTER_AN = 0x01,
}
impl Crst {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Crst {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Crst {
    #[inline(always)]
    fn from(val: u8) -> Crst {
        Crst::from_bits(val)
    }
}
impl From<Crst> for u8 {
    #[inline(always)]
    fn from(val: Crst) -> u8 {
        Crst::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Ctm {
    #[doc = "Timer Mode: every rising PCLK edge"]
    TIMER_MODE = 0x0,
    #[doc = "Counter Mode: TC is incremented on rising edges on the CAP input selected by bits 3:2."]
    COUNTER_MODE_RISING_EDGE = 0x01,
    #[doc = "Counter Mode: TC is incremented on falling edges on the CAP input selected by bits 3:2."]
    COUNTER_MODE_FALLING_EDGE = 0x02,
    #[doc = "Counter Mode: TC is incremented on both edges on the CAP input selected by bits 3:2."]
    COUNTER_MODE_BOTH_EDGES = 0x03,
}
impl Ctm {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Ctm {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Ctm {
    #[inline(always)]
    fn from(val: u8) -> Ctm {
        Ctm::from_bits(val)
    }
}
impl From<Ctm> for u8 {
    #[inline(always)]
    fn from(val: Ctm) -> u8 {
        Ctm::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Emc {
    #[doc = "Do Nothing."]
    DO_NOTHING = 0x0,
    #[doc = "Clear the corresponding External Match bit/output to 0 (CT16Bn_MAT0 pin is LOW if pinned out)."]
    CLEAR_THE_CORRESPOND = 0x01,
    #[doc = "Set the corresponding External Match bit/output to 1 (CT16Bn_MAT0 pin is HIGH if pinned out)."]
    SET_THE_CORRESPONDIN = 0x02,
    #[doc = "Toggle the corresponding External Match bit/output."]
    TOGGLE_THE_CORRESPON = 0x03,
}
impl Emc {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Emc {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Emc {
    #[inline(always)]
    fn from(val: u8) -> Emc {
        Emc::from_bits(val)
    }
}
impl From<Emc> for u8 {
    #[inline(always)]
    fn from(val: Emc) -> u8 {
        Emc::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum SelCc {
    #[doc = "Rising Edge of CT16B0_CAP0 clears the timer (if bit 4 is set)."]
    RISING_EDGE_CAP0 = 0x0,
    #[doc = "Falling Edge of CT16B0_CCAP0 clears the timer (if bit 4 is set)."]
    FALLING_EDGE_CAP0 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    #[doc = "Rising Edge of CT16B0_CAP1 clears the timer (if bit 4 is set)."]
    RISING_EDGE_CAP1 = 0x04,
    #[doc = "Falling Edge of CT16B0_CAP1 clears the timer (if bit 4 is set)."]
    FALLING_EDGE_CAP1 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl SelCc {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> SelCc {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for SelCc {
    #[inline(always)]
    fn from(val: u8) -> SelCc {
        SelCc::from_bits(val)
    }
}
impl From<SelCc> for u8 {
    #[inline(always)]
    fn from(val: SelCc) -> u8 {
        SelCc::to_bits(val)
    }
}

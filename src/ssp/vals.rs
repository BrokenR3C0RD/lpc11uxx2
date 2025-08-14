#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Cpha {
    #[doc = "SPI controller captures serial data on the first clock transition of the frame, that is, the transition away from the inter-frame state of the clock line."]
    FIRSTCLOCK = 0x0,
    #[doc = "SPI controller captures serial data on the second clock transition of the frame, that is, the transition back to the inter-frame state of the clock line."]
    SECONDCLOCK = 0x01,
}
impl Cpha {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Cpha {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Cpha {
    #[inline(always)]
    fn from(val: u8) -> Cpha {
        Cpha::from_bits(val)
    }
}
impl From<Cpha> for u8 {
    #[inline(always)]
    fn from(val: Cpha) -> u8 {
        Cpha::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Cpol {
    #[doc = "SPI controller maintains the bus clock low between frames."]
    LOW = 0x0,
    #[doc = "SPI controller maintains the bus clock high between frames."]
    HIGH = 0x01,
}
impl Cpol {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Cpol {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Cpol {
    #[inline(always)]
    fn from(val: u8) -> Cpol {
        Cpol::from_bits(val)
    }
}
impl From<Cpol> for u8 {
    #[inline(always)]
    fn from(val: Cpol) -> u8 {
        Cpol::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Dss {
    _RESERVED_0 = 0x0,
    _RESERVED_1 = 0x01,
    _RESERVED_2 = 0x02,
    #[doc = "4-bit transfer"]
    _4_BIT_TRANSFER = 0x03,
    #[doc = "5-bit transfer"]
    _5_BIT_TRANSFER = 0x04,
    #[doc = "6-bit transfer"]
    _6_BIT_TRANSFER = 0x05,
    #[doc = "7-bit transfer"]
    _7_BIT_TRANSFER = 0x06,
    #[doc = "8-bit transfer"]
    _8_BIT_TRANSFER = 0x07,
    #[doc = "9-bit transfer"]
    _9_BIT_TRANSFER = 0x08,
    #[doc = "10-bit transfer"]
    _10_BIT_TRANSFER = 0x09,
    #[doc = "11-bit transfer"]
    _11_BIT_TRANSFER = 0x0a,
    #[doc = "12-bit transfer"]
    _12_BIT_TRANSFER = 0x0b,
    #[doc = "13-bit transfer"]
    _13_BIT_TRANSFER = 0x0c,
    #[doc = "14-bit transfer"]
    _14_BIT_TRANSFER = 0x0d,
    #[doc = "15-bit transfer"]
    _15_BIT_TRANSFER = 0x0e,
    #[doc = "16-bit transfer"]
    _16_BIT_TRANSFER = 0x0f,
}
impl Dss {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Dss {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Dss {
    #[inline(always)]
    fn from(val: u8) -> Dss {
        Dss::from_bits(val)
    }
}
impl From<Dss> for u8 {
    #[inline(always)]
    fn from(val: Dss) -> u8 {
        Dss::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Frf {
    #[doc = "SPI"]
    SPI = 0x0,
    #[doc = "TI"]
    TI = 0x01,
    #[doc = "Microwire"]
    MICROWIRE = 0x02,
    _RESERVED_3 = 0x03,
}
impl Frf {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Frf {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Frf {
    #[inline(always)]
    fn from(val: u8) -> Frf {
        Frf::from_bits(val)
    }
}
impl From<Frf> for u8 {
    #[inline(always)]
    fn from(val: Frf) -> u8 {
        Frf::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Lbm {
    #[doc = "During normal operation."]
    DURING_NORMAL_OPERAT = 0x0,
    #[doc = "Serial input is taken from the serial output (MOSI or MISO) rather than the serial input pin (MISO or MOSI respectively)."]
    SERIAL_INPUT_IS_TAKE = 0x01,
}
impl Lbm {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Lbm {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Lbm {
    #[inline(always)]
    fn from(val: u8) -> Lbm {
        Lbm::from_bits(val)
    }
}
impl From<Lbm> for u8 {
    #[inline(always)]
    fn from(val: Lbm) -> u8 {
        Lbm::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Ms {
    #[doc = "The SPI controller acts as a master on the bus, driving the SCLK, MOSI, and SSEL lines and receiving the MISO line."]
    MASTER = 0x0,
    #[doc = "The SPI controller acts as a slave on the bus, driving MISO line and receiving SCLK, MOSI, and SSEL lines."]
    SLAVE = 0x01,
}
impl Ms {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Ms {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Ms {
    #[inline(always)]
    fn from(val: u8) -> Ms {
        Ms::from_bits(val)
    }
}
impl From<Ms> for u8 {
    #[inline(always)]
    fn from(val: Ms) -> u8 {
        Ms::to_bits(val)
    }
}

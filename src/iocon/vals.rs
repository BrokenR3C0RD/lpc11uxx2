#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Admode {
    #[doc = "Analog input mode."]
    ANALOG = 0x0,
    #[doc = "Digital functional mode."]
    DIGITAL = 0x01,
}
impl Admode {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Admode {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Admode {
    #[inline(always)]
    fn from(val: u8) -> Admode {
        Admode::from_bits(val)
    }
}
impl From<Admode> for u8 {
    #[inline(always)]
    fn from(val: Admode) -> u8 {
        Admode::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPIO0_0 {
    #[doc = "RESET."]
    RESET = 0x0,
    #[doc = "PIO0_0."]
    PIO = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPIO0_0 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPIO0_0 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPIO0_0 {
    #[inline(always)]
    fn from(val: u8) -> FuncPIO0_0 {
        FuncPIO0_0::from_bits(val)
    }
}
impl From<FuncPIO0_0> for u8 {
    #[inline(always)]
    fn from(val: FuncPIO0_0) -> u8 {
        FuncPIO0_0::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPIO0_1 {
    #[doc = "PIO0_1."]
    PIO = 0x0,
    #[doc = "CLKOUT."]
    CLKOUT = 0x01,
    #[doc = "CT32B0_MAT2."]
    CT32B0_MAT2 = 0x02,
    #[doc = "USB_FTOGGLE."]
    USB_FTOGGLE = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPIO0_1 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPIO0_1 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPIO0_1 {
    #[inline(always)]
    fn from(val: u8) -> FuncPIO0_1 {
        FuncPIO0_1::from_bits(val)
    }
}
impl From<FuncPIO0_1> for u8 {
    #[inline(always)]
    fn from(val: FuncPIO0_1) -> u8 {
        FuncPIO0_1::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPIO0_10 {
    #[doc = "SWCLK."]
    SWCLK = 0x0,
    #[doc = "PIO0_10."]
    PIO = 0x01,
    #[doc = "SCK0."]
    SCK0 = 0x02,
    #[doc = "CT16B0_MAT2."]
    CT16B0_MAT2 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPIO0_10 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPIO0_10 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPIO0_10 {
    #[inline(always)]
    fn from(val: u8) -> FuncPIO0_10 {
        FuncPIO0_10::from_bits(val)
    }
}
impl From<FuncPIO0_10> for u8 {
    #[inline(always)]
    fn from(val: FuncPIO0_10) -> u8 {
        FuncPIO0_10::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPIO0_11 {
    #[doc = "TDI."]
    TDI = 0x0,
    #[doc = "PIO0_11."]
    PIO = 0x01,
    #[doc = "AD0."]
    AD0 = 0x02,
    #[doc = "CT32B0_MAT3."]
    CT32B0_MAT3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPIO0_11 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPIO0_11 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPIO0_11 {
    #[inline(always)]
    fn from(val: u8) -> FuncPIO0_11 {
        FuncPIO0_11::from_bits(val)
    }
}
impl From<FuncPIO0_11> for u8 {
    #[inline(always)]
    fn from(val: FuncPIO0_11) -> u8 {
        FuncPIO0_11::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPIO0_12 {
    #[doc = "TMS."]
    TMS = 0x0,
    #[doc = "PIO0_12."]
    PIO = 0x01,
    #[doc = "AD1."]
    AD1 = 0x02,
    #[doc = "CT32B1_CAP0."]
    CT32B1_CAP0 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPIO0_12 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPIO0_12 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPIO0_12 {
    #[inline(always)]
    fn from(val: u8) -> FuncPIO0_12 {
        FuncPIO0_12::from_bits(val)
    }
}
impl From<FuncPIO0_12> for u8 {
    #[inline(always)]
    fn from(val: FuncPIO0_12) -> u8 {
        FuncPIO0_12::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPIO0_13 {
    #[doc = "TDO."]
    TDO = 0x0,
    #[doc = "PIO0_13."]
    PIO = 0x01,
    #[doc = "AD2."]
    AD2 = 0x02,
    #[doc = "CT32B1_MAT0."]
    CT32B1_MAT0 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPIO0_13 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPIO0_13 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPIO0_13 {
    #[inline(always)]
    fn from(val: u8) -> FuncPIO0_13 {
        FuncPIO0_13::from_bits(val)
    }
}
impl From<FuncPIO0_13> for u8 {
    #[inline(always)]
    fn from(val: FuncPIO0_13) -> u8 {
        FuncPIO0_13::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPIO0_14 {
    #[doc = "TRST."]
    TRST = 0x0,
    #[doc = "PIO0_14."]
    PIO = 0x01,
    #[doc = "AD3."]
    AD3 = 0x02,
    #[doc = "CT32B1_MAT1."]
    CT32B1_MAT1 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPIO0_14 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPIO0_14 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPIO0_14 {
    #[inline(always)]
    fn from(val: u8) -> FuncPIO0_14 {
        FuncPIO0_14::from_bits(val)
    }
}
impl From<FuncPIO0_14> for u8 {
    #[inline(always)]
    fn from(val: FuncPIO0_14) -> u8 {
        FuncPIO0_14::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPIO0_15 {
    #[doc = "SWDIO."]
    SWDIO = 0x0,
    #[doc = "PIO0_15."]
    PIO = 0x01,
    #[doc = "AD4."]
    AD4 = 0x02,
    #[doc = "CT32B1_MAT2."]
    CT32B1_MAT2 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPIO0_15 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPIO0_15 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPIO0_15 {
    #[inline(always)]
    fn from(val: u8) -> FuncPIO0_15 {
        FuncPIO0_15::from_bits(val)
    }
}
impl From<FuncPIO0_15> for u8 {
    #[inline(always)]
    fn from(val: FuncPIO0_15) -> u8 {
        FuncPIO0_15::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPIO0_16 {
    #[doc = "PIO0_16."]
    PIO = 0x0,
    #[doc = "AD5."]
    AD5 = 0x01,
    #[doc = "CT32B1_MAT3."]
    CT32B1_MAT3 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPIO0_16 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPIO0_16 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPIO0_16 {
    #[inline(always)]
    fn from(val: u8) -> FuncPIO0_16 {
        FuncPIO0_16::from_bits(val)
    }
}
impl From<FuncPIO0_16> for u8 {
    #[inline(always)]
    fn from(val: FuncPIO0_16) -> u8 {
        FuncPIO0_16::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPIO0_17 {
    #[doc = "PIO0_17."]
    PIO = 0x0,
    #[doc = "RTS."]
    RTS = 0x01,
    #[doc = "CT32B0_CAP0."]
    CT32B0_CAP0 = 0x02,
    #[doc = "SCLK (UART synchronous clock)."]
    SCLK_UART_SYNCHRONO = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPIO0_17 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPIO0_17 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPIO0_17 {
    #[inline(always)]
    fn from(val: u8) -> FuncPIO0_17 {
        FuncPIO0_17::from_bits(val)
    }
}
impl From<FuncPIO0_17> for u8 {
    #[inline(always)]
    fn from(val: FuncPIO0_17) -> u8 {
        FuncPIO0_17::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPIO0_18 {
    #[doc = "PIO0_18."]
    PIO = 0x0,
    #[doc = "RXD."]
    RXD = 0x01,
    #[doc = "CT32B0_MAT0."]
    CT32B0_MAT0 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPIO0_18 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPIO0_18 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPIO0_18 {
    #[inline(always)]
    fn from(val: u8) -> FuncPIO0_18 {
        FuncPIO0_18::from_bits(val)
    }
}
impl From<FuncPIO0_18> for u8 {
    #[inline(always)]
    fn from(val: FuncPIO0_18) -> u8 {
        FuncPIO0_18::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPIO0_19 {
    #[doc = "PIO0_19."]
    PIO = 0x0,
    #[doc = "TXD."]
    TXD = 0x01,
    #[doc = "CT32B0_MAT1."]
    CT32B0_MAT1 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPIO0_19 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPIO0_19 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPIO0_19 {
    #[inline(always)]
    fn from(val: u8) -> FuncPIO0_19 {
        FuncPIO0_19::from_bits(val)
    }
}
impl From<FuncPIO0_19> for u8 {
    #[inline(always)]
    fn from(val: FuncPIO0_19) -> u8 {
        FuncPIO0_19::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPIO0_2 {
    #[doc = "PIO0_2."]
    PIO = 0x0,
    #[doc = "SSEL0."]
    SSEL0 = 0x01,
    #[doc = "CT16B0_CAP0."]
    CT16B0_CAP0 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPIO0_2 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPIO0_2 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPIO0_2 {
    #[inline(always)]
    fn from(val: u8) -> FuncPIO0_2 {
        FuncPIO0_2::from_bits(val)
    }
}
impl From<FuncPIO0_2> for u8 {
    #[inline(always)]
    fn from(val: FuncPIO0_2) -> u8 {
        FuncPIO0_2::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPIO0_20 {
    #[doc = "PIO0_20."]
    PIO = 0x0,
    #[doc = "CT16B1_CAP0."]
    CT16B1_CAP0 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPIO0_20 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPIO0_20 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPIO0_20 {
    #[inline(always)]
    fn from(val: u8) -> FuncPIO0_20 {
        FuncPIO0_20::from_bits(val)
    }
}
impl From<FuncPIO0_20> for u8 {
    #[inline(always)]
    fn from(val: FuncPIO0_20) -> u8 {
        FuncPIO0_20::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPIO0_21 {
    #[doc = "PIO0_21."]
    PIO = 0x0,
    #[doc = "CT16B1_MAT0."]
    CT16B1_MAT0 = 0x01,
    #[doc = "MOSI1."]
    MOSI1 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPIO0_21 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPIO0_21 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPIO0_21 {
    #[inline(always)]
    fn from(val: u8) -> FuncPIO0_21 {
        FuncPIO0_21::from_bits(val)
    }
}
impl From<FuncPIO0_21> for u8 {
    #[inline(always)]
    fn from(val: FuncPIO0_21) -> u8 {
        FuncPIO0_21::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPIO0_22 {
    #[doc = "PIO0_22."]
    PIO = 0x0,
    #[doc = "AD6."]
    AD6 = 0x01,
    #[doc = "CT16B1_MAT1."]
    CT16B1_MAT1 = 0x02,
    #[doc = "MISO1."]
    MISO1 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPIO0_22 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPIO0_22 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPIO0_22 {
    #[inline(always)]
    fn from(val: u8) -> FuncPIO0_22 {
        FuncPIO0_22::from_bits(val)
    }
}
impl From<FuncPIO0_22> for u8 {
    #[inline(always)]
    fn from(val: FuncPIO0_22) -> u8 {
        FuncPIO0_22::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPIO0_23 {
    #[doc = "PIO0_23."]
    PIO = 0x0,
    #[doc = "AD7."]
    AD7 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPIO0_23 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPIO0_23 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPIO0_23 {
    #[inline(always)]
    fn from(val: u8) -> FuncPIO0_23 {
        FuncPIO0_23::from_bits(val)
    }
}
impl From<FuncPIO0_23> for u8 {
    #[inline(always)]
    fn from(val: FuncPIO0_23) -> u8 {
        FuncPIO0_23::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPIO0_3 {
    #[doc = "PIO0_3."]
    PIO = 0x0,
    #[doc = "USB_VBUS."]
    USB_VBUS = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPIO0_3 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPIO0_3 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPIO0_3 {
    #[inline(always)]
    fn from(val: u8) -> FuncPIO0_3 {
        FuncPIO0_3::from_bits(val)
    }
}
impl From<FuncPIO0_3> for u8 {
    #[inline(always)]
    fn from(val: FuncPIO0_3) -> u8 {
        FuncPIO0_3::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPIO0_4 {
    #[doc = "PIO0_4 (open-drain pin)."]
    PIO = 0x0,
    #[doc = "I2C SCL (open-drain pin)."]
    I2C_SCL_OPEN_DRAIN = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPIO0_4 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPIO0_4 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPIO0_4 {
    #[inline(always)]
    fn from(val: u8) -> FuncPIO0_4 {
        FuncPIO0_4::from_bits(val)
    }
}
impl From<FuncPIO0_4> for u8 {
    #[inline(always)]
    fn from(val: FuncPIO0_4) -> u8 {
        FuncPIO0_4::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPIO0_5 {
    #[doc = "PIO0_5 (open-drain pin)."]
    PIO = 0x0,
    #[doc = "I2C SDA (open-drain pin)."]
    I2C_SDA_OPEN_DRAIN = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPIO0_5 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPIO0_5 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPIO0_5 {
    #[inline(always)]
    fn from(val: u8) -> FuncPIO0_5 {
        FuncPIO0_5::from_bits(val)
    }
}
impl From<FuncPIO0_5> for u8 {
    #[inline(always)]
    fn from(val: FuncPIO0_5) -> u8 {
        FuncPIO0_5::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPIO0_6 {
    #[doc = "PIO0_6."]
    PIO = 0x0,
    #[doc = "USB_CONNECT."]
    USB_CONNECT = 0x01,
    #[doc = "SCK0."]
    SCK0 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPIO0_6 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPIO0_6 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPIO0_6 {
    #[inline(always)]
    fn from(val: u8) -> FuncPIO0_6 {
        FuncPIO0_6::from_bits(val)
    }
}
impl From<FuncPIO0_6> for u8 {
    #[inline(always)]
    fn from(val: FuncPIO0_6) -> u8 {
        FuncPIO0_6::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPIO0_7 {
    #[doc = "PIO0_7."]
    PIO = 0x0,
    #[doc = "CTS."]
    CTS = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPIO0_7 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPIO0_7 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPIO0_7 {
    #[inline(always)]
    fn from(val: u8) -> FuncPIO0_7 {
        FuncPIO0_7::from_bits(val)
    }
}
impl From<FuncPIO0_7> for u8 {
    #[inline(always)]
    fn from(val: FuncPIO0_7) -> u8 {
        FuncPIO0_7::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPIO0_8 {
    #[doc = "PIO0_8."]
    PIO = 0x0,
    #[doc = "MISO0."]
    MISO0 = 0x01,
    #[doc = "CT16B0_MAT0."]
    CT16B0_MAT0 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPIO0_8 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPIO0_8 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPIO0_8 {
    #[inline(always)]
    fn from(val: u8) -> FuncPIO0_8 {
        FuncPIO0_8::from_bits(val)
    }
}
impl From<FuncPIO0_8> for u8 {
    #[inline(always)]
    fn from(val: FuncPIO0_8) -> u8 {
        FuncPIO0_8::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPIO0_9 {
    #[doc = "PIO0_9."]
    PIO = 0x0,
    #[doc = "MOSI0."]
    MOSI0 = 0x01,
    #[doc = "CT16B0_MAT1."]
    CT16B0_MAT1 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPIO0_9 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPIO0_9 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPIO0_9 {
    #[inline(always)]
    fn from(val: u8) -> FuncPIO0_9 {
        FuncPIO0_9::from_bits(val)
    }
}
impl From<FuncPIO0_9> for u8 {
    #[inline(always)]
    fn from(val: FuncPIO0_9) -> u8 {
        FuncPIO0_9::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio1_0 {
    #[doc = "PIO1_0."]
    PIO = 0x0,
    #[doc = "CT32B1_MAT1."]
    CT32B1_MAT1 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPio1_0 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio1_0 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio1_0 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio1_0 {
        FuncPio1_0::from_bits(val)
    }
}
impl From<FuncPio1_0> for u8 {
    #[inline(always)]
    fn from(val: FuncPio1_0) -> u8 {
        FuncPio1_0::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio1_1 {
    #[doc = "PIO1_1."]
    PIO = 0x0,
    #[doc = "CT32B1_MAT1."]
    CT32B1_MAT1 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPio1_1 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio1_1 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio1_1 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio1_1 {
        FuncPio1_1::from_bits(val)
    }
}
impl From<FuncPio1_1> for u8 {
    #[inline(always)]
    fn from(val: FuncPio1_1) -> u8 {
        FuncPio1_1::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio1_10 {
    #[doc = "PIO1_10."]
    PIO = 0x0,
    _RESERVED_1 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPio1_10 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio1_10 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio1_10 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio1_10 {
        FuncPio1_10::from_bits(val)
    }
}
impl From<FuncPio1_10> for u8 {
    #[inline(always)]
    fn from(val: FuncPio1_10) -> u8 {
        FuncPio1_10::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio1_11 {
    #[doc = "PIO1_11."]
    PIO = 0x0,
    _RESERVED_1 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPio1_11 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio1_11 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio1_11 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio1_11 {
        FuncPio1_11::from_bits(val)
    }
}
impl From<FuncPio1_11> for u8 {
    #[inline(always)]
    fn from(val: FuncPio1_11) -> u8 {
        FuncPio1_11::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio1_12 {
    #[doc = "PIO1_12."]
    PIO = 0x0,
    _RESERVED_1 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPio1_12 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio1_12 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio1_12 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio1_12 {
        FuncPio1_12::from_bits(val)
    }
}
impl From<FuncPio1_12> for u8 {
    #[inline(always)]
    fn from(val: FuncPio1_12) -> u8 {
        FuncPio1_12::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio1_13 {
    #[doc = "PIO1_13."]
    PIO = 0x0,
    #[doc = "DTR."]
    DTR = 0x01,
    #[doc = "CT16B0_MAT0."]
    CT16B0_MAT0 = 0x02,
    #[doc = "TXD."]
    TXD = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPio1_13 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio1_13 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio1_13 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio1_13 {
        FuncPio1_13::from_bits(val)
    }
}
impl From<FuncPio1_13> for u8 {
    #[inline(always)]
    fn from(val: FuncPio1_13) -> u8 {
        FuncPio1_13::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio1_14 {
    #[doc = "PIO1_14."]
    PIO = 0x0,
    #[doc = "DSR."]
    DSR = 0x01,
    #[doc = "CT16B0_MAT1."]
    CT16B0_MAT1 = 0x02,
    #[doc = "RXD."]
    RXD = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPio1_14 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio1_14 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio1_14 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio1_14 {
        FuncPio1_14::from_bits(val)
    }
}
impl From<FuncPio1_14> for u8 {
    #[inline(always)]
    fn from(val: FuncPio1_14) -> u8 {
        FuncPio1_14::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio1_15 {
    #[doc = "PIO1_15."]
    PIO = 0x0,
    #[doc = "DCD."]
    DCD = 0x01,
    #[doc = "CT16B0_MAT2."]
    CT16B0_MAT2 = 0x02,
    #[doc = "SCK1."]
    SCK1 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPio1_15 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio1_15 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio1_15 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio1_15 {
        FuncPio1_15::from_bits(val)
    }
}
impl From<FuncPio1_15> for u8 {
    #[inline(always)]
    fn from(val: FuncPio1_15) -> u8 {
        FuncPio1_15::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio1_16 {
    #[doc = "PIO1_16."]
    PIO = 0x0,
    #[doc = "RI."]
    RI = 0x01,
    #[doc = "CT16B0_CAP0."]
    CT16B0_CAP0 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPio1_16 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio1_16 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio1_16 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio1_16 {
        FuncPio1_16::from_bits(val)
    }
}
impl From<FuncPio1_16> for u8 {
    #[inline(always)]
    fn from(val: FuncPio1_16) -> u8 {
        FuncPio1_16::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio1_17 {
    #[doc = "PIO1_17."]
    PIO = 0x0,
    #[doc = "CT16B0_CAP1"]
    CT16B0_CAP1 = 0x01,
    #[doc = "RXD"]
    RXD = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPio1_17 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio1_17 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio1_17 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio1_17 {
        FuncPio1_17::from_bits(val)
    }
}
impl From<FuncPio1_17> for u8 {
    #[inline(always)]
    fn from(val: FuncPio1_17) -> u8 {
        FuncPio1_17::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio1_18 {
    #[doc = "PIO1_18"]
    PIO = 0x0,
    #[doc = "CT16B1_CAP1"]
    CT16B1_CAP1 = 0x01,
    #[doc = "TXD"]
    TXD = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPio1_18 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio1_18 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio1_18 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio1_18 {
        FuncPio1_18::from_bits(val)
    }
}
impl From<FuncPio1_18> for u8 {
    #[inline(always)]
    fn from(val: FuncPio1_18) -> u8 {
        FuncPio1_18::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio1_19 {
    #[doc = "PIO1_19."]
    PIO = 0x0,
    #[doc = "DTR."]
    DTR = 0x01,
    #[doc = "SSEL1."]
    SSEL1 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPio1_19 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio1_19 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio1_19 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio1_19 {
        FuncPio1_19::from_bits(val)
    }
}
impl From<FuncPio1_19> for u8 {
    #[inline(always)]
    fn from(val: FuncPio1_19) -> u8 {
        FuncPio1_19::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio1_2 {
    #[doc = "PIO1_2."]
    PIO = 0x0,
    #[doc = "CT32B1_MAT2."]
    CT32B1_MAT2 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPio1_2 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio1_2 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio1_2 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio1_2 {
        FuncPio1_2::from_bits(val)
    }
}
impl From<FuncPio1_2> for u8 {
    #[inline(always)]
    fn from(val: FuncPio1_2) -> u8 {
        FuncPio1_2::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio1_20 {
    #[doc = "PIO1_20."]
    PIO = 0x0,
    #[doc = "DSR."]
    DSR = 0x01,
    #[doc = "SCK1."]
    SCK1 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPio1_20 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio1_20 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio1_20 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio1_20 {
        FuncPio1_20::from_bits(val)
    }
}
impl From<FuncPio1_20> for u8 {
    #[inline(always)]
    fn from(val: FuncPio1_20) -> u8 {
        FuncPio1_20::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio1_21 {
    #[doc = "PIO1_21."]
    PIO = 0x0,
    #[doc = "DCD."]
    DCD = 0x01,
    #[doc = "MISO1."]
    MISO1 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPio1_21 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio1_21 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio1_21 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio1_21 {
        FuncPio1_21::from_bits(val)
    }
}
impl From<FuncPio1_21> for u8 {
    #[inline(always)]
    fn from(val: FuncPio1_21) -> u8 {
        FuncPio1_21::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio1_22 {
    #[doc = "PIO1_22."]
    PIO = 0x0,
    #[doc = "RI."]
    RI = 0x01,
    #[doc = "MOSI1."]
    MOSI1 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPio1_22 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio1_22 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio1_22 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio1_22 {
        FuncPio1_22::from_bits(val)
    }
}
impl From<FuncPio1_22> for u8 {
    #[inline(always)]
    fn from(val: FuncPio1_22) -> u8 {
        FuncPio1_22::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio1_23 {
    #[doc = "PIO1_23."]
    PIO = 0x0,
    #[doc = "CT16B1_MAT1."]
    CT16B1_MAT1 = 0x01,
    #[doc = "SSEL1."]
    SSEL1 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPio1_23 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio1_23 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio1_23 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio1_23 {
        FuncPio1_23::from_bits(val)
    }
}
impl From<FuncPio1_23> for u8 {
    #[inline(always)]
    fn from(val: FuncPio1_23) -> u8 {
        FuncPio1_23::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio1_24 {
    #[doc = "PIO1_24."]
    PIO = 0x0,
    #[doc = "CT32B0_MAT0."]
    CT32B0_MAT0 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPio1_24 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio1_24 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio1_24 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio1_24 {
        FuncPio1_24::from_bits(val)
    }
}
impl From<FuncPio1_24> for u8 {
    #[inline(always)]
    fn from(val: FuncPio1_24) -> u8 {
        FuncPio1_24::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio1_25 {
    #[doc = "PIO1_25."]
    PIO = 0x0,
    #[doc = "CT32B0_MAT1."]
    CT32B0_MAT1 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPio1_25 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio1_25 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio1_25 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio1_25 {
        FuncPio1_25::from_bits(val)
    }
}
impl From<FuncPio1_25> for u8 {
    #[inline(always)]
    fn from(val: FuncPio1_25) -> u8 {
        FuncPio1_25::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio1_26 {
    #[doc = "PIO1_26."]
    PIO = 0x0,
    #[doc = "CT32B0_MAT2"]
    CT32B0_MAT2 = 0x01,
    #[doc = "RXD."]
    RXD = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPio1_26 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio1_26 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio1_26 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio1_26 {
        FuncPio1_26::from_bits(val)
    }
}
impl From<FuncPio1_26> for u8 {
    #[inline(always)]
    fn from(val: FuncPio1_26) -> u8 {
        FuncPio1_26::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio1_27 {
    #[doc = "PIO1_27."]
    PIO = 0x0,
    #[doc = "CT32B0_MAT3."]
    CT32B0_MAT3 = 0x01,
    #[doc = "TXD."]
    TXD = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPio1_27 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio1_27 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio1_27 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio1_27 {
        FuncPio1_27::from_bits(val)
    }
}
impl From<FuncPio1_27> for u8 {
    #[inline(always)]
    fn from(val: FuncPio1_27) -> u8 {
        FuncPio1_27::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio1_28 {
    #[doc = "PIO1_28."]
    PIO = 0x0,
    #[doc = "CT32B0_CAP0."]
    CT32B0_CAP0 = 0x01,
    #[doc = "SCLK."]
    SCLK = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPio1_28 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio1_28 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio1_28 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio1_28 {
        FuncPio1_28::from_bits(val)
    }
}
impl From<FuncPio1_28> for u8 {
    #[inline(always)]
    fn from(val: FuncPio1_28) -> u8 {
        FuncPio1_28::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio1_29 {
    #[doc = "PIO1_29."]
    PIO = 0x0,
    #[doc = "SCK0."]
    SCK0 = 0x01,
    #[doc = "CT32B0_CAP1."]
    CT32B0_CAP1 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPio1_29 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio1_29 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio1_29 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio1_29 {
        FuncPio1_29::from_bits(val)
    }
}
impl From<FuncPio1_29> for u8 {
    #[inline(always)]
    fn from(val: FuncPio1_29) -> u8 {
        FuncPio1_29::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio1_3 {
    #[doc = "PIO1_3."]
    PIO = 0x0,
    #[doc = "CT32B1_MAT3."]
    CT32B1_MAT3 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPio1_3 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio1_3 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio1_3 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio1_3 {
        FuncPio1_3::from_bits(val)
    }
}
impl From<FuncPio1_3> for u8 {
    #[inline(always)]
    fn from(val: FuncPio1_3) -> u8 {
        FuncPio1_3::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio1_31 {
    #[doc = "PIO1_31."]
    PIO = 0x0,
    _RESERVED_1 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPio1_31 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio1_31 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio1_31 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio1_31 {
        FuncPio1_31::from_bits(val)
    }
}
impl From<FuncPio1_31> for u8 {
    #[inline(always)]
    fn from(val: FuncPio1_31) -> u8 {
        FuncPio1_31::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio1_4 {
    #[doc = "PIO1_4."]
    PIO = 0x0,
    #[doc = "CT32B1_CAP0."]
    CT32B1_CAP0 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPio1_4 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio1_4 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio1_4 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio1_4 {
        FuncPio1_4::from_bits(val)
    }
}
impl From<FuncPio1_4> for u8 {
    #[inline(always)]
    fn from(val: FuncPio1_4) -> u8 {
        FuncPio1_4::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio1_5 {
    #[doc = "PIO1_5."]
    PIO = 0x0,
    #[doc = "CT32B1_CAP1."]
    CT32B1_CAP1 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPio1_5 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio1_5 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio1_5 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio1_5 {
        FuncPio1_5::from_bits(val)
    }
}
impl From<FuncPio1_5> for u8 {
    #[inline(always)]
    fn from(val: FuncPio1_5) -> u8 {
        FuncPio1_5::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio1_6 {
    #[doc = "PIO1_6."]
    PIO = 0x0,
    _RESERVED_1 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPio1_6 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio1_6 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio1_6 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio1_6 {
        FuncPio1_6::from_bits(val)
    }
}
impl From<FuncPio1_6> for u8 {
    #[inline(always)]
    fn from(val: FuncPio1_6) -> u8 {
        FuncPio1_6::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio1_7 {
    #[doc = "PIO1_7."]
    PIO = 0x0,
    _RESERVED_1 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPio1_7 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio1_7 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio1_7 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio1_7 {
        FuncPio1_7::from_bits(val)
    }
}
impl From<FuncPio1_7> for u8 {
    #[inline(always)]
    fn from(val: FuncPio1_7) -> u8 {
        FuncPio1_7::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio1_8 {
    #[doc = "PIO1_8."]
    PIO = 0x0,
    _RESERVED_1 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPio1_8 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio1_8 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio1_8 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio1_8 {
        FuncPio1_8::from_bits(val)
    }
}
impl From<FuncPio1_8> for u8 {
    #[inline(always)]
    fn from(val: FuncPio1_8) -> u8 {
        FuncPio1_8::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio1_9 {
    #[doc = "PIO1_9."]
    PIO = 0x0,
    _RESERVED_1 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPio1_9 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio1_9 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio1_9 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio1_9 {
        FuncPio1_9::from_bits(val)
    }
}
impl From<FuncPio1_9> for u8 {
    #[inline(always)]
    fn from(val: FuncPio1_9) -> u8 {
        FuncPio1_9::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum I2cmode {
    #[doc = "Standard mode/ Fast-mode I2C."]
    STANDARD_FAST_I2C = 0x0,
    #[doc = "Standard I/O functionality"]
    PIO = 0x01,
    #[doc = "Fast-mode Plus I2C"]
    FAST_MODE_PLUS_I2C = 0x02,
    _RESERVED_3 = 0x03,
}
impl I2cmode {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> I2cmode {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for I2cmode {
    #[inline(always)]
    fn from(val: u8) -> I2cmode {
        I2cmode::from_bits(val)
    }
}
impl From<I2cmode> for u8 {
    #[inline(always)]
    fn from(val: I2cmode) -> u8 {
        I2cmode::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Mode {
    #[doc = "Inactive (no pull-down/pull-up resistor enabled)."]
    FLOATING = 0x0,
    #[doc = "Pull-down resistor enabled."]
    PULL_DOWN = 0x01,
    #[doc = "Pull-up resistor enabled."]
    PULL_UP = 0x02,
    #[doc = "Repeater mode."]
    REPEATER_MODE = 0x03,
}
impl Mode {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Mode {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Mode {
    #[inline(always)]
    fn from(val: u8) -> Mode {
        Mode::from_bits(val)
    }
}
impl From<Mode> for u8 {
    #[inline(always)]
    fn from(val: Mode) -> u8 {
        Mode::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio016Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio016Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio016Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio016Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio016Inv {
        Pio016Inv::from_bits(val)
    }
}
impl From<Pio016Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio016Inv) -> u8 {
        Pio016Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio017Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio017Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio017Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio017Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio017Inv {
        Pio017Inv::from_bits(val)
    }
}
impl From<Pio017Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio017Inv) -> u8 {
        Pio017Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio018Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio018Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio018Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio018Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio018Inv {
        Pio018Inv::from_bits(val)
    }
}
impl From<Pio018Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio018Inv) -> u8 {
        Pio018Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio019Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio019Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio019Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio019Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio019Inv {
        Pio019Inv::from_bits(val)
    }
}
impl From<Pio019Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio019Inv) -> u8 {
        Pio019Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio01Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio01Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio01Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio01Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio01Inv {
        Pio01Inv::from_bits(val)
    }
}
impl From<Pio01Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio01Inv) -> u8 {
        Pio01Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio020Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio020Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio020Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio020Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio020Inv {
        Pio020Inv::from_bits(val)
    }
}
impl From<Pio020Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio020Inv) -> u8 {
        Pio020Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio021Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio021Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio021Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio021Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio021Inv {
        Pio021Inv::from_bits(val)
    }
}
impl From<Pio021Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio021Inv) -> u8 {
        Pio021Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio022Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio022Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio022Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio022Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio022Inv {
        Pio022Inv::from_bits(val)
    }
}
impl From<Pio022Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio022Inv) -> u8 {
        Pio022Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio023Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio023Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio023Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio023Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio023Inv {
        Pio023Inv::from_bits(val)
    }
}
impl From<Pio023Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio023Inv) -> u8 {
        Pio023Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio02Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio02Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio02Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio02Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio02Inv {
        Pio02Inv::from_bits(val)
    }
}
impl From<Pio02Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio02Inv) -> u8 {
        Pio02Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio03Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio03Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio03Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio03Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio03Inv {
        Pio03Inv::from_bits(val)
    }
}
impl From<Pio03Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio03Inv) -> u8 {
        Pio03Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio06Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio06Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio06Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio06Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio06Inv {
        Pio06Inv::from_bits(val)
    }
}
impl From<Pio06Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio06Inv) -> u8 {
        Pio06Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio07Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio07Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio07Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio07Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio07Inv {
        Pio07Inv::from_bits(val)
    }
}
impl From<Pio07Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio07Inv) -> u8 {
        Pio07Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio08Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio08Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio08Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio08Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio08Inv {
        Pio08Inv::from_bits(val)
    }
}
impl From<Pio08Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio08Inv) -> u8 {
        Pio08Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio09Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio09Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio09Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio09Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio09Inv {
        Pio09Inv::from_bits(val)
    }
}
impl From<Pio09Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio09Inv) -> u8 {
        Pio09Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio10Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio10Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio10Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio10Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio10Inv {
        Pio10Inv::from_bits(val)
    }
}
impl From<Pio10Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio10Inv) -> u8 {
        Pio10Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio110Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio110Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio110Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio110Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio110Inv {
        Pio110Inv::from_bits(val)
    }
}
impl From<Pio110Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio110Inv) -> u8 {
        Pio110Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio111Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio111Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio111Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio111Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio111Inv {
        Pio111Inv::from_bits(val)
    }
}
impl From<Pio111Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio111Inv) -> u8 {
        Pio111Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio112Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio112Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio112Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio112Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio112Inv {
        Pio112Inv::from_bits(val)
    }
}
impl From<Pio112Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio112Inv) -> u8 {
        Pio112Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio113Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio113Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio113Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio113Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio113Inv {
        Pio113Inv::from_bits(val)
    }
}
impl From<Pio113Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio113Inv) -> u8 {
        Pio113Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio114Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio114Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio114Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio114Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio114Inv {
        Pio114Inv::from_bits(val)
    }
}
impl From<Pio114Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio114Inv) -> u8 {
        Pio114Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio115Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio115Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio115Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio115Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio115Inv {
        Pio115Inv::from_bits(val)
    }
}
impl From<Pio115Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio115Inv) -> u8 {
        Pio115Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio116Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio116Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio116Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio116Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio116Inv {
        Pio116Inv::from_bits(val)
    }
}
impl From<Pio116Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio116Inv) -> u8 {
        Pio116Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio117Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio117Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio117Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio117Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio117Inv {
        Pio117Inv::from_bits(val)
    }
}
impl From<Pio117Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio117Inv) -> u8 {
        Pio117Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio118Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio118Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio118Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio118Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio118Inv {
        Pio118Inv::from_bits(val)
    }
}
impl From<Pio118Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio118Inv) -> u8 {
        Pio118Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio119Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio119Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio119Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio119Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio119Inv {
        Pio119Inv::from_bits(val)
    }
}
impl From<Pio119Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio119Inv) -> u8 {
        Pio119Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio11Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio11Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio11Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio11Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio11Inv {
        Pio11Inv::from_bits(val)
    }
}
impl From<Pio11Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio11Inv) -> u8 {
        Pio11Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio120Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio120Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio120Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio120Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio120Inv {
        Pio120Inv::from_bits(val)
    }
}
impl From<Pio120Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio120Inv) -> u8 {
        Pio120Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio121Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio121Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio121Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio121Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio121Inv {
        Pio121Inv::from_bits(val)
    }
}
impl From<Pio121Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio121Inv) -> u8 {
        Pio121Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio122Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio122Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio122Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio122Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio122Inv {
        Pio122Inv::from_bits(val)
    }
}
impl From<Pio122Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio122Inv) -> u8 {
        Pio122Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio123Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio123Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio123Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio123Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio123Inv {
        Pio123Inv::from_bits(val)
    }
}
impl From<Pio123Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio123Inv) -> u8 {
        Pio123Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio124Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio124Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio124Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio124Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio124Inv {
        Pio124Inv::from_bits(val)
    }
}
impl From<Pio124Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio124Inv) -> u8 {
        Pio124Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio125Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio125Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio125Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio125Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio125Inv {
        Pio125Inv::from_bits(val)
    }
}
impl From<Pio125Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio125Inv) -> u8 {
        Pio125Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio126Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio126Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio126Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio126Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio126Inv {
        Pio126Inv::from_bits(val)
    }
}
impl From<Pio126Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio126Inv) -> u8 {
        Pio126Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio127Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio127Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio127Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio127Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio127Inv {
        Pio127Inv::from_bits(val)
    }
}
impl From<Pio127Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio127Inv) -> u8 {
        Pio127Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio128Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio128Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio128Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio128Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio128Inv {
        Pio128Inv::from_bits(val)
    }
}
impl From<Pio128Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio128Inv) -> u8 {
        Pio128Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio129Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio129Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio129Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio129Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio129Inv {
        Pio129Inv::from_bits(val)
    }
}
impl From<Pio129Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio129Inv) -> u8 {
        Pio129Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio12Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio12Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio12Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio12Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio12Inv {
        Pio12Inv::from_bits(val)
    }
}
impl From<Pio12Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio12Inv) -> u8 {
        Pio12Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio131Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio131Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio131Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio131Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio131Inv {
        Pio131Inv::from_bits(val)
    }
}
impl From<Pio131Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio131Inv) -> u8 {
        Pio131Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio13Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio13Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio13Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio13Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio13Inv {
        Pio13Inv::from_bits(val)
    }
}
impl From<Pio13Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio13Inv) -> u8 {
        Pio13Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio14Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio14Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio14Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio14Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio14Inv {
        Pio14Inv::from_bits(val)
    }
}
impl From<Pio14Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio14Inv) -> u8 {
        Pio14Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio15Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio15Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio15Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio15Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio15Inv {
        Pio15Inv::from_bits(val)
    }
}
impl From<Pio15Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio15Inv) -> u8 {
        Pio15Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio16Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio16Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio16Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio16Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio16Inv {
        Pio16Inv::from_bits(val)
    }
}
impl From<Pio16Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio16Inv) -> u8 {
        Pio16Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio17Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio17Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio17Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio17Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio17Inv {
        Pio17Inv::from_bits(val)
    }
}
impl From<Pio17Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio17Inv) -> u8 {
        Pio17Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio18Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio18Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio18Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio18Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio18Inv {
        Pio18Inv::from_bits(val)
    }
}
impl From<Pio18Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio18Inv) -> u8 {
        Pio18Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pio19Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl Pio19Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pio19Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pio19Inv {
    #[inline(always)]
    fn from(val: u8) -> Pio19Inv {
        Pio19Inv::from_bits(val)
    }
}
impl From<Pio19Inv> for u8 {
    #[inline(always)]
    fn from(val: Pio19Inv) -> u8 {
        Pio19Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum ResetPio00Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl ResetPio00Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> ResetPio00Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for ResetPio00Inv {
    #[inline(always)]
    fn from(val: u8) -> ResetPio00Inv {
        ResetPio00Inv::from_bits(val)
    }
}
impl From<ResetPio00Inv> for u8 {
    #[inline(always)]
    fn from(val: ResetPio00Inv) -> u8 {
        ResetPio00Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum SwclkPio010Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl SwclkPio010Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> SwclkPio010Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for SwclkPio010Inv {
    #[inline(always)]
    fn from(val: u8) -> SwclkPio010Inv {
        SwclkPio010Inv::from_bits(val)
    }
}
impl From<SwclkPio010Inv> for u8 {
    #[inline(always)]
    fn from(val: SwclkPio010Inv) -> u8 {
        SwclkPio010Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum SwdioPio015Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl SwdioPio015Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> SwdioPio015Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for SwdioPio015Inv {
    #[inline(always)]
    fn from(val: u8) -> SwdioPio015Inv {
        SwdioPio015Inv::from_bits(val)
    }
}
impl From<SwdioPio015Inv> for u8 {
    #[inline(always)]
    fn from(val: SwdioPio015Inv) -> u8 {
        SwdioPio015Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum TdiPio011Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl TdiPio011Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> TdiPio011Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for TdiPio011Inv {
    #[inline(always)]
    fn from(val: u8) -> TdiPio011Inv {
        TdiPio011Inv::from_bits(val)
    }
}
impl From<TdiPio011Inv> for u8 {
    #[inline(always)]
    fn from(val: TdiPio011Inv) -> u8 {
        TdiPio011Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum TdoPio013Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl TdoPio013Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> TdoPio013Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for TdoPio013Inv {
    #[inline(always)]
    fn from(val: u8) -> TdoPio013Inv {
        TdoPio013Inv::from_bits(val)
    }
}
impl From<TdoPio013Inv> for u8 {
    #[inline(always)]
    fn from(val: TdoPio013Inv) -> u8 {
        TdoPio013Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum TmsPio012Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl TmsPio012Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> TmsPio012Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for TmsPio012Inv {
    #[inline(always)]
    fn from(val: u8) -> TmsPio012Inv {
        TmsPio012Inv::from_bits(val)
    }
}
impl From<TmsPio012Inv> for u8 {
    #[inline(always)]
    fn from(val: TmsPio012Inv) -> u8 {
        TmsPio012Inv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum TrstPio014Inv {
    #[doc = "Input not inverted (HIGH on pin reads as 1, LOW on pin reads as 0)."]
    INPUT_NOT_INVERTED = 0x0,
    #[doc = "Input inverted (HIGH on pin reads as 0, LOW on pin reads as 1)."]
    INPUT_INVERTED_HIGH = 0x01,
}
impl TrstPio014Inv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> TrstPio014Inv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for TrstPio014Inv {
    #[inline(always)]
    fn from(val: u8) -> TrstPio014Inv {
        TrstPio014Inv::from_bits(val)
    }
}
impl From<TrstPio014Inv> for u8 {
    #[inline(always)]
    fn from(val: TrstPio014Inv) -> u8 {
        TrstPio014Inv::to_bits(val)
    }
}

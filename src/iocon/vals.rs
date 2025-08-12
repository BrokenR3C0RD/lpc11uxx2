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
pub enum Filtr {
    #[doc = "Filter enabled."]
    ENABLED = 0x0,
    #[doc = "Filter disabled."]
    DISABLED = 0x01,
}
impl Filtr {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Filtr {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Filtr {
    #[inline(always)]
    fn from(val: u8) -> Filtr {
        Filtr::from_bits(val)
    }
}
impl From<Filtr> for u8 {
    #[inline(always)]
    fn from(val: Filtr) -> u8 {
        Filtr::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio0_0 {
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
impl FuncPio0_0 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio0_0 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio0_0 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio0_0 {
        FuncPio0_0::from_bits(val)
    }
}
impl From<FuncPio0_0> for u8 {
    #[inline(always)]
    fn from(val: FuncPio0_0) -> u8 {
        FuncPio0_0::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio0_1 {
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
impl FuncPio0_1 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio0_1 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio0_1 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio0_1 {
        FuncPio0_1::from_bits(val)
    }
}
impl From<FuncPio0_1> for u8 {
    #[inline(always)]
    fn from(val: FuncPio0_1) -> u8 {
        FuncPio0_1::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio0_10 {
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
impl FuncPio0_10 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio0_10 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio0_10 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio0_10 {
        FuncPio0_10::from_bits(val)
    }
}
impl From<FuncPio0_10> for u8 {
    #[inline(always)]
    fn from(val: FuncPio0_10) -> u8 {
        FuncPio0_10::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio0_11 {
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
impl FuncPio0_11 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio0_11 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio0_11 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio0_11 {
        FuncPio0_11::from_bits(val)
    }
}
impl From<FuncPio0_11> for u8 {
    #[inline(always)]
    fn from(val: FuncPio0_11) -> u8 {
        FuncPio0_11::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio0_12 {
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
impl FuncPio0_12 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio0_12 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio0_12 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio0_12 {
        FuncPio0_12::from_bits(val)
    }
}
impl From<FuncPio0_12> for u8 {
    #[inline(always)]
    fn from(val: FuncPio0_12) -> u8 {
        FuncPio0_12::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio0_13 {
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
impl FuncPio0_13 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio0_13 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio0_13 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio0_13 {
        FuncPio0_13::from_bits(val)
    }
}
impl From<FuncPio0_13> for u8 {
    #[inline(always)]
    fn from(val: FuncPio0_13) -> u8 {
        FuncPio0_13::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio0_14 {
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
impl FuncPio0_14 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio0_14 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio0_14 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio0_14 {
        FuncPio0_14::from_bits(val)
    }
}
impl From<FuncPio0_14> for u8 {
    #[inline(always)]
    fn from(val: FuncPio0_14) -> u8 {
        FuncPio0_14::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio0_15 {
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
impl FuncPio0_15 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio0_15 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio0_15 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio0_15 {
        FuncPio0_15::from_bits(val)
    }
}
impl From<FuncPio0_15> for u8 {
    #[inline(always)]
    fn from(val: FuncPio0_15) -> u8 {
        FuncPio0_15::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio0_16 {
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
impl FuncPio0_16 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio0_16 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio0_16 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio0_16 {
        FuncPio0_16::from_bits(val)
    }
}
impl From<FuncPio0_16> for u8 {
    #[inline(always)]
    fn from(val: FuncPio0_16) -> u8 {
        FuncPio0_16::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio0_17 {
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
impl FuncPio0_17 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio0_17 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio0_17 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio0_17 {
        FuncPio0_17::from_bits(val)
    }
}
impl From<FuncPio0_17> for u8 {
    #[inline(always)]
    fn from(val: FuncPio0_17) -> u8 {
        FuncPio0_17::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio0_18 {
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
impl FuncPio0_18 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio0_18 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio0_18 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio0_18 {
        FuncPio0_18::from_bits(val)
    }
}
impl From<FuncPio0_18> for u8 {
    #[inline(always)]
    fn from(val: FuncPio0_18) -> u8 {
        FuncPio0_18::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio0_19 {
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
impl FuncPio0_19 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio0_19 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio0_19 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio0_19 {
        FuncPio0_19::from_bits(val)
    }
}
impl From<FuncPio0_19> for u8 {
    #[inline(always)]
    fn from(val: FuncPio0_19) -> u8 {
        FuncPio0_19::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio0_2 {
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
impl FuncPio0_2 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio0_2 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio0_2 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio0_2 {
        FuncPio0_2::from_bits(val)
    }
}
impl From<FuncPio0_2> for u8 {
    #[inline(always)]
    fn from(val: FuncPio0_2) -> u8 {
        FuncPio0_2::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio0_20 {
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
impl FuncPio0_20 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio0_20 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio0_20 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio0_20 {
        FuncPio0_20::from_bits(val)
    }
}
impl From<FuncPio0_20> for u8 {
    #[inline(always)]
    fn from(val: FuncPio0_20) -> u8 {
        FuncPio0_20::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio0_21 {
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
impl FuncPio0_21 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio0_21 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio0_21 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio0_21 {
        FuncPio0_21::from_bits(val)
    }
}
impl From<FuncPio0_21> for u8 {
    #[inline(always)]
    fn from(val: FuncPio0_21) -> u8 {
        FuncPio0_21::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio0_22 {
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
impl FuncPio0_22 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio0_22 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio0_22 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio0_22 {
        FuncPio0_22::from_bits(val)
    }
}
impl From<FuncPio0_22> for u8 {
    #[inline(always)]
    fn from(val: FuncPio0_22) -> u8 {
        FuncPio0_22::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio0_23 {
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
impl FuncPio0_23 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio0_23 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio0_23 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio0_23 {
        FuncPio0_23::from_bits(val)
    }
}
impl From<FuncPio0_23> for u8 {
    #[inline(always)]
    fn from(val: FuncPio0_23) -> u8 {
        FuncPio0_23::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio0_3 {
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
impl FuncPio0_3 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio0_3 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio0_3 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio0_3 {
        FuncPio0_3::from_bits(val)
    }
}
impl From<FuncPio0_3> for u8 {
    #[inline(always)]
    fn from(val: FuncPio0_3) -> u8 {
        FuncPio0_3::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio0_4 {
    #[doc = "PIO0_4 (open-drain pin)."]
    PIO = 0x0,
    #[doc = "I2C SCL (open-drain pin)."]
    I2C_SCL = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPio0_4 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio0_4 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio0_4 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio0_4 {
        FuncPio0_4::from_bits(val)
    }
}
impl From<FuncPio0_4> for u8 {
    #[inline(always)]
    fn from(val: FuncPio0_4) -> u8 {
        FuncPio0_4::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio0_5 {
    #[doc = "PIO0_5 (open-drain pin)."]
    PIO = 0x0,
    #[doc = "I2C SDA (open-drain pin)."]
    I2C_SDA = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl FuncPio0_5 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio0_5 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio0_5 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio0_5 {
        FuncPio0_5::from_bits(val)
    }
}
impl From<FuncPio0_5> for u8 {
    #[inline(always)]
    fn from(val: FuncPio0_5) -> u8 {
        FuncPio0_5::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio0_6 {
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
impl FuncPio0_6 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio0_6 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio0_6 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio0_6 {
        FuncPio0_6::from_bits(val)
    }
}
impl From<FuncPio0_6> for u8 {
    #[inline(always)]
    fn from(val: FuncPio0_6) -> u8 {
        FuncPio0_6::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio0_7 {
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
impl FuncPio0_7 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio0_7 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio0_7 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio0_7 {
        FuncPio0_7::from_bits(val)
    }
}
impl From<FuncPio0_7> for u8 {
    #[inline(always)]
    fn from(val: FuncPio0_7) -> u8 {
        FuncPio0_7::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio0_8 {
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
impl FuncPio0_8 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio0_8 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio0_8 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio0_8 {
        FuncPio0_8::from_bits(val)
    }
}
impl From<FuncPio0_8> for u8 {
    #[inline(always)]
    fn from(val: FuncPio0_8) -> u8 {
        FuncPio0_8::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum FuncPio0_9 {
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
impl FuncPio0_9 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> FuncPio0_9 {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for FuncPio0_9 {
    #[inline(always)]
    fn from(val: u8) -> FuncPio0_9 {
        FuncPio0_9::from_bits(val)
    }
}
impl From<FuncPio0_9> for u8 {
    #[inline(always)]
    fn from(val: FuncPio0_9) -> u8 {
        FuncPio0_9::to_bits(val)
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
    STANDARD_MODE = 0x0,
    #[doc = "Standard I/O functionality"]
    STANDARD_IO = 0x01,
    #[doc = "Fast-mode Plus I2C"]
    FAST_MODE_PLUS = 0x02,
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
    REPEATER = 0x03,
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
pub enum Od {
    #[doc = "Disable."]
    DISABLED = 0x0,
    #[doc = "Open-drain mode enabled. This is not a true open-drain mode."]
    OPEN_DRAIN = 0x01,
}
impl Od {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Od {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Od {
    #[inline(always)]
    fn from(val: u8) -> Od {
        Od::from_bits(val)
    }
}
impl From<Od> for u8 {
    #[inline(always)]
    fn from(val: Od) -> u8 {
        Od::to_bits(val)
    }
}

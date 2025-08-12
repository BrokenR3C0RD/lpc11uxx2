#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Burst {
    #[doc = "Software-controlled mode: Conversions are software-controlled and require 11 clocks."]
    SOFTWARE_CONTROLLED = 0x0,
    #[doc = "Hardware scan mode: The AD converter does repeated conversions at the rate selected by the CLKS field, scanning (if necessary) through the pins selected by 1s in the SEL field. The first conversion after the start corresponds to the least-significant bit set to 1 in the SEL field, then the next higher bits (pins) set to 1 are scanned if applicable. Repeated conversions can be terminated by clearing this bit, but the conversion in progress when this bit is cleared will be completed. Important: START bits must be 000 when BURST = 1 or conversions will not start."]
    HARDWARE_SCAN = 0x01,
}
impl Burst {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Burst {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Burst {
    #[inline(always)]
    fn from(val: u8) -> Burst {
        Burst::from_bits(val)
    }
}
impl From<Burst> for u8 {
    #[inline(always)]
    fn from(val: Burst) -> u8 {
        Burst::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Clks {
    #[doc = "11 clocks / 10 bits"]
    _11_CLOCKS_10_BITS = 0x0,
    #[doc = "10 clocks / 9 bits"]
    _10_CLOCKS_9_BITS = 0x01,
    #[doc = "9 clocks / 8 bits"]
    _9_CLOCKS_8_BITS = 0x02,
    #[doc = "8 clocks / 7 bits"]
    _8_CLOCKS_7_BITS = 0x03,
    #[doc = "7 clocks / 6 bits"]
    _7_CLOCKS_6_BITS = 0x04,
    #[doc = "6 clocks / 5 bits"]
    _6_CLOCKS_5_BITS = 0x05,
    #[doc = "5 clocks / 4 bits"]
    _5_CLOCKS_4_BITS = 0x06,
    #[doc = "4 clocks / 3 bits"]
    _4_CLOCKS_3_BITS = 0x07,
}
impl Clks {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Clks {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Clks {
    #[inline(always)]
    fn from(val: u8) -> Clks {
        Clks::from_bits(val)
    }
}
impl From<Clks> for u8 {
    #[inline(always)]
    fn from(val: Clks) -> u8 {
        Clks::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Edge {
    #[doc = "Start conversion on a rising edge on the selected CAP/MAT signal."]
    RISING = 0x0,
    #[doc = "Start conversion on a falling edge on the selected CAP/MAT signal."]
    FALLING = 0x01,
}
impl Edge {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Edge {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Edge {
    #[inline(always)]
    fn from(val: u8) -> Edge {
        Edge::from_bits(val)
    }
}
impl From<Edge> for u8 {
    #[inline(always)]
    fn from(val: Edge) -> u8 {
        Edge::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Start {
    #[doc = "No start (this value should be used when clearing PDN to 0)."]
    NO_START = 0x0,
    #[doc = "Start conversion now."]
    START_NOW = 0x01,
    #[doc = "Start conversion when the edge selected by bit 27 occurs on PIO0_2/SSEL/CT16B0_CAP0."]
    PIO0_2 = 0x02,
    #[doc = "Start conversion when the edge selected by bit 27 occurs on PIO1_5/DIR/CT32B0_CAP0."]
    PIO1_5 = 0x03,
    #[doc = "Start conversion when the edge selected by bit 27 occurs on CT32B0_MAT0\\[1\\]."]
    CT32B0_MAT0 = 0x04,
    #[doc = "Start conversion when the edge selected by bit 27 occurs on CT32B0_MAT1\\[1\\]."]
    CT32B0_MAT1 = 0x05,
    #[doc = "Start conversion when the edge selected by bit 27 occurs on CT16B0_MAT0\\[1\\]."]
    CT16B0_MAT0 = 0x06,
    #[doc = "Start conversion when the edge selected by bit 27 occurs on CT16B0_MAT1\\[1\\]."]
    CT16B0_MAT1 = 0x07,
}
impl Start {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Start {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Start {
    #[inline(always)]
    fn from(val: u8) -> Start {
        Start::from_bits(val)
    }
}
impl From<Start> for u8 {
    #[inline(always)]
    fn from(val: Start) -> u8 {
        Start::to_bits(val)
    }
}

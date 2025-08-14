#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum ApClk {
    #[doc = "Under hardware control."]
    UNDER_HARDWARE_CONTR = 0x0,
    #[doc = "Forced HIGH."]
    FORCED_HIGH = 0x01,
}
impl ApClk {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> ApClk {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for ApClk {
    #[inline(always)]
    fn from(val: u8) -> ApClk {
        ApClk::from_bits(val)
    }
}
impl From<ApClk> for u8 {
    #[inline(always)]
    fn from(val: ApClk) -> u8 {
        ApClk::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Bodintval {
    _RESERVED_0 = 0x0,
    #[doc = "Level 1:The interrupt assertion threshold voltage is 2.22 V; the interrupt de-assertion threshold voltage is 2.35 V."]
    LEVEL_1 = 0x01,
    #[doc = "Level 2: The interrupt assertion threshold voltage is 2.52 V; the interrupt de-assertion threshold voltage is 2.66 V."]
    LEVEL_2 = 0x02,
    #[doc = "Level 3: The interrupt assertion threshold voltage is 2.80 V; the interrupt de-assertion threshold voltage is 2.90 V."]
    LEVEL_3 = 0x03,
}
impl Bodintval {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Bodintval {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Bodintval {
    #[inline(always)]
    fn from(val: u8) -> Bodintval {
        Bodintval::from_bits(val)
    }
}
impl From<Bodintval> for u8 {
    #[inline(always)]
    fn from(val: Bodintval) -> u8 {
        Bodintval::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Bodrstlev {
    #[doc = "Level 0: The reset assertion threshold voltage is 1.46 V; the reset de-assertion threshold voltage is 1.63 V."]
    LEVEL_0 = 0x0,
    #[doc = "Level 1: The reset assertion threshold voltage is 2.06 V; the reset de-assertion threshold voltage is 2.15 V."]
    LEVEL_1 = 0x01,
    #[doc = "Level 2: The reset assertion threshold voltage is 2.35 V; the reset de-assertion threshold voltage is 2.43 V."]
    LEVEL_2 = 0x02,
    #[doc = "Level 3: The reset assertion threshold voltage is 2.63 V; the reset de-assertion threshold voltage is 2.71 V."]
    LEVEL_3 = 0x03,
}
impl Bodrstlev {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Bodrstlev {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Bodrstlev {
    #[inline(always)]
    fn from(val: u8) -> Bodrstlev {
        Bodrstlev::from_bits(val)
    }
}
impl From<Bodrstlev> for u8 {
    #[inline(always)]
    fn from(val: Bodrstlev) -> u8 {
        Bodrstlev::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Bypass {
    #[doc = "Oscillator is not bypassed."]
    OSCILLATOR_IS_NOT_BY = 0x0,
    #[doc = "Bypass enabled. PLL input (sys_osc_clk) is fed directly from the XTALIN pin bypassing the oscillator. Use this mode when using an external clock source instead of the crystal oscillator."]
    BYPASS_ENABLED_PLL = 0x01,
}
impl Bypass {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Bypass {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Bypass {
    #[inline(always)]
    fn from(val: u8) -> Bypass {
        Bypass::from_bits(val)
    }
}
impl From<Bypass> for u8 {
    #[inline(always)]
    fn from(val: Bypass) -> u8 {
        Bypass::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum ClkoutselSel {
    #[doc = "IRC oscillator"]
    IRC_OSCILLATOR = 0x0,
    #[doc = "Crystal oscillator (SYSOSC)"]
    CRYSTAL_OSCILLATOR = 0x01,
    #[doc = "LF oscillator (watchdog oscillator)"]
    LF_OSCILLATOR_WATCH = 0x02,
    #[doc = "Main clock"]
    MAIN_CLOCK = 0x03,
}
impl ClkoutselSel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> ClkoutselSel {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for ClkoutselSel {
    #[inline(always)]
    fn from(val: u8) -> ClkoutselSel {
        ClkoutselSel::from_bits(val)
    }
}
impl From<ClkoutselSel> for u8 {
    #[inline(always)]
    fn from(val: ClkoutselSel) -> u8 {
        ClkoutselSel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Freqrange {
    #[doc = "1 - 20 MHz frequency range."]
    _1__20_MHZ = 0x0,
    #[doc = "15 - 25 MHz frequency range"]
    _15__25_MHZ = 0x01,
}
impl Freqrange {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Freqrange {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Freqrange {
    #[inline(always)]
    fn from(val: u8) -> Freqrange {
        Freqrange::from_bits(val)
    }
}
impl From<Freqrange> for u8 {
    #[inline(always)]
    fn from(val: Freqrange) -> u8 {
        Freqrange::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Freqsel {
    _RESERVED_0 = 0x0,
    #[doc = "0.6 MHz"]
    _0_6_MHZ = 0x01,
    #[doc = "1.05 MHz"]
    _1_05_MHZ = 0x02,
    #[doc = "1.4 MHz"]
    _1_4_MHZ = 0x03,
    #[doc = "1.75 MHz"]
    _1_75_MHZ = 0x04,
    #[doc = "2.1 MHz"]
    _2_1_MHZ = 0x05,
    #[doc = "2.4 MHz"]
    _2_4_MHZ = 0x06,
    #[doc = "2.7 MHz"]
    _2_7_MHZ = 0x07,
    #[doc = "3.0 MHz"]
    _3_0_MHZ = 0x08,
    #[doc = "3.25 MHz"]
    _3_25_MHZ = 0x09,
    #[doc = "3.5 MHz"]
    _3_5_MHZ = 0x0a,
    #[doc = "3.75 MHz"]
    _3_75_MHZ = 0x0b,
    #[doc = "4.0 MHz"]
    _4_0_MHZ = 0x0c,
    #[doc = "4.2 MHz"]
    _4_2_MHZ = 0x0d,
    #[doc = "4.4 MHz"]
    _4_4_MHZ = 0x0e,
    #[doc = "4.6 MHz"]
    _4_6_MHZ = 0x0f,
}
impl Freqsel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Freqsel {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Freqsel {
    #[inline(always)]
    fn from(val: u8) -> Freqsel {
        Freqsel::from_bits(val)
    }
}
impl From<Freqsel> for u8 {
    #[inline(always)]
    fn from(val: Freqsel) -> u8 {
        Freqsel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum MainclkselSel {
    #[doc = "IRC Oscillator"]
    IRC = 0x0,
    #[doc = "PLL input"]
    PLL_IN = 0x01,
    #[doc = "Watchdog oscillator"]
    WDTOSC = 0x02,
    #[doc = "PLL output"]
    PLL_OUT = 0x03,
}
impl MainclkselSel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> MainclkselSel {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for MainclkselSel {
    #[inline(always)]
    fn from(val: u8) -> MainclkselSel {
        MainclkselSel::from_bits(val)
    }
}
impl From<MainclkselSel> for u8 {
    #[inline(always)]
    fn from(val: MainclkselSel) -> u8 {
        MainclkselSel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Map {
    #[doc = "Boot Loader Mode. Interrupt vectors are re-mapped to Boot ROM."]
    BOOT_LOADER = 0x0,
    #[doc = "User RAM Mode. Interrupt vectors are re-mapped to Static RAM."]
    USER_RAM = 0x01,
    #[doc = "User Flash Mode. Interrupt vectors are not re-mapped and reside in Flash."]
    USER_FLASH = 0x02,
    _RESERVED_3 = 0x03,
}
impl Map {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Map {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Map {
    #[inline(always)]
    fn from(val: u8) -> Map {
        Map::from_bits(val)
    }
}
impl From<Map> for u8 {
    #[inline(always)]
    fn from(val: Map) -> u8 {
        Map::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum NeedClkst {
    #[doc = "LOW"]
    LOW = 0x0,
    #[doc = "HIGH"]
    HIGH = 0x01,
}
impl NeedClkst {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> NeedClkst {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for NeedClkst {
    #[inline(always)]
    fn from(val: u8) -> NeedClkst {
        NeedClkst::from_bits(val)
    }
}
impl From<NeedClkst> for u8 {
    #[inline(always)]
    fn from(val: NeedClkst) -> u8 {
        NeedClkst::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum PdCfg {
    #[doc = "Powered"]
    POWERED = 0x0,
    #[doc = "Powered down"]
    POWERED_DOWN = 0x01,
}
impl PdCfg {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> PdCfg {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for PdCfg {
    #[inline(always)]
    fn from(val: u8) -> PdCfg {
        PdCfg::from_bits(val)
    }
}
impl From<PdCfg> for u8 {
    #[inline(always)]
    fn from(val: PdCfg) -> u8 {
        PdCfg::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum PllclkselSel {
    #[doc = "IRC"]
    IRC = 0x0,
    #[doc = "Crystal Oscillator (SYSOSC)"]
    SYSOSC = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
}
impl PllclkselSel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> PllclkselSel {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for PllclkselSel {
    #[inline(always)]
    fn from(val: u8) -> PllclkselSel {
        PllclkselSel::from_bits(val)
    }
}
impl From<PllclkselSel> for u8 {
    #[inline(always)]
    fn from(val: PllclkselSel) -> u8 {
        PllclkselSel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum PllctrlPsel {
    #[doc = "P = 1"]
    P_EQ_1 = 0x0,
    #[doc = "P = 2"]
    P_EQ_2 = 0x01,
    #[doc = "P = 4"]
    P_EQ_4 = 0x02,
    #[doc = "P = 8"]
    P_EQ_8 = 0x03,
}
impl PllctrlPsel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> PllctrlPsel {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for PllctrlPsel {
    #[inline(always)]
    fn from(val: u8) -> PllctrlPsel {
        PllctrlPsel::from_bits(val)
    }
}
impl From<PllctrlPsel> for u8 {
    #[inline(always)]
    fn from(val: PllctrlPsel) -> u8 {
        PllctrlPsel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum PolClk {
    #[doc = "Falling edge of the USB need_clock triggers the USB wake-up (default)."]
    FALLING_EDGE_OF_THE = 0x0,
    #[doc = "Rising edge of the USB need_clock triggers the USB wake-up."]
    RISING_EDGE_OF_THE_U = 0x01,
}
impl PolClk {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> PolClk {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for PolClk {
    #[inline(always)]
    fn from(val: u8) -> PolClk {
        PolClk::from_bits(val)
    }
}
impl From<PolClk> for u8 {
    #[inline(always)]
    fn from(val: PolClk) -> u8 {
        PolClk::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum RstN {
    #[doc = "Resets the I2C peripheral."]
    ASSERTED = 0x0,
    #[doc = "I2C reset de-asserted."]
    DEASSERTED = 0x01,
}
impl RstN {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> RstN {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for RstN {
    #[inline(always)]
    fn from(val: u8) -> RstN {
        RstN::from_bits(val)
    }
}
impl From<RstN> for u8 {
    #[inline(always)]
    fn from(val: RstN) -> u8 {
        RstN::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum UenEna {
    #[doc = "No change"]
    NO_CHANGE = 0x0,
    #[doc = "Update clock source"]
    UPDATE = 0x01,
}
impl UenEna {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> UenEna {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for UenEna {
    #[inline(always)]
    fn from(val: u8) -> UenEna {
        UenEna::from_bits(val)
    }
}
impl From<UenEna> for u8 {
    #[inline(always)]
    fn from(val: UenEna) -> u8 {
        UenEna::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum UsbclkselSel {
    #[doc = "USB PLL out"]
    USB_PLL_OUT = 0x0,
    #[doc = "Main clock"]
    MAINCLK = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
}
impl UsbclkselSel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> UsbclkselSel {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for UsbclkselSel {
    #[inline(always)]
    fn from(val: u8) -> UsbclkselSel {
        UsbclkselSel::from_bits(val)
    }
}
impl From<UsbclkselSel> for u8 {
    #[inline(always)]
    fn from(val: UsbclkselSel) -> u8 {
        UsbclkselSel::to_bits(val)
    }
}

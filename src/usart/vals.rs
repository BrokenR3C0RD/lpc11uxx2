#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Abeointen {
    #[doc = "Disable end of auto-baud Interrupt."]
    DISABLE_END_OF_AUTO = 0x0,
    #[doc = "Enable end of auto-baud Interrupt."]
    ENABLE_END_OF_AUTO_B = 0x01,
}
impl Abeointen {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Abeointen {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Abeointen {
    #[inline(always)]
    fn from(val: u8) -> Abeointen {
        Abeointen::from_bits(val)
    }
}
impl From<Abeointen> for u8 {
    #[inline(always)]
    fn from(val: Abeointen) -> u8 {
        Abeointen::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Abtointen {
    #[doc = "Disable auto-baud time-out Interrupt."]
    DISABLE_AUTO_BAUD_TI = 0x0,
    #[doc = "Enable auto-baud time-out Interrupt."]
    ENABLE_AUTO_BAUD_TIM = 0x01,
}
impl Abtointen {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Abtointen {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Abtointen {
    #[inline(always)]
    fn from(val: u8) -> Abtointen {
        Abtointen::from_bits(val)
    }
}
impl From<Abtointen> for u8 {
    #[inline(always)]
    fn from(val: Abtointen) -> u8 {
        Abtointen::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Ccclr {
    #[doc = "CSCEN is under software control."]
    CSCEN_IS_UNDER_SOFTW = 0x0,
    #[doc = "Hardware clears CSCEN after each character is received."]
    HARDWARE_CLEARS_CSCE = 0x01,
}
impl Ccclr {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Ccclr {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Ccclr {
    #[inline(always)]
    fn from(val: u8) -> Ccclr {
        Ccclr::from_bits(val)
    }
}
impl From<Ccclr> for u8 {
    #[inline(always)]
    fn from(val: Ccclr) -> u8 {
        Ccclr::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Csrc {
    #[doc = "Synchronous slave mode (SCLK in)"]
    SLAVE = 0x0,
    #[doc = "Synchronous master mode (SCLK out)"]
    MASTER = 0x01,
}
impl Csrc {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Csrc {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Csrc {
    #[inline(always)]
    fn from(val: u8) -> Csrc {
        Csrc::from_bits(val)
    }
}
impl From<Csrc> for u8 {
    #[inline(always)]
    fn from(val: Csrc) -> u8 {
        Csrc::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Dlab {
    #[doc = "Disable access to Divisor Latches."]
    LOCK = 0x0,
    #[doc = "Enable access to Divisor Latches."]
    UNLOCK = 0x01,
}
impl Dlab {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Dlab {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Dlab {
    #[inline(always)]
    fn from(val: u8) -> Dlab {
        Dlab::from_bits(val)
    }
}
impl From<Dlab> for u8 {
    #[inline(always)]
    fn from(val: Dlab) -> u8 {
        Dlab::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Fes {
    #[doc = "RxD is sampled on the rising edge of SCLK"]
    RISING = 0x0,
    #[doc = "RxD is sampled on the falling edge of SCLK"]
    FALLING = 0x01,
}
impl Fes {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Fes {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Fes {
    #[inline(always)]
    fn from(val: u8) -> Fes {
        Fes::from_bits(val)
    }
}
impl From<Fes> for u8 {
    #[inline(always)]
    fn from(val: Fes) -> u8 {
        Fes::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Hden {
    #[doc = "Disable half-duplex mode."]
    DISABLE_HALF_DUPLEX = 0x0,
    #[doc = "Enable half-duplex mode."]
    ENABLE_HALF_DUPLEX_M = 0x01,
}
impl Hden {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Hden {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Hden {
    #[inline(always)]
    fn from(val: u8) -> Hden {
        Hden::from_bits(val)
    }
}
impl From<Hden> for u8 {
    #[inline(always)]
    fn from(val: Hden) -> u8 {
        Hden::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Intclr {
    #[doc = "Writing a 0 has no impact."]
    NO_IMPACT = 0x0,
    #[doc = "Writing a 1 will clear the corresponding interrupt in the IIR."]
    CLEAR = 0x01,
}
impl Intclr {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Intclr {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Intclr {
    #[inline(always)]
    fn from(val: u8) -> Intclr {
        Intclr::from_bits(val)
    }
}
impl From<Intclr> for u8 {
    #[inline(always)]
    fn from(val: Intclr) -> u8 {
        Intclr::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Intid {
    #[doc = "4 - Modem status"]
    _4_MODEM_STATUS = 0x0,
    #[doc = "3 - THRE Interrupt."]
    _3_THRE_INTERRUPT = 0x01,
    #[doc = "2a - Receive Data Available (RDA)."]
    _2A__RECEIVE_DATA_AV = 0x02,
    #[doc = "1 - Receive Line Status (RLS)."]
    _1_RECEIVE_LINE_S = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    #[doc = "2b - Character Time-out Indicator (CTI)."]
    _2B__CHARACTER_TIME = 0x06,
    _RESERVED_7 = 0x07,
}
impl Intid {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Intid {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Intid {
    #[inline(always)]
    fn from(val: u8) -> Intid {
        Intid::from_bits(val)
    }
}
impl From<Intid> for u8 {
    #[inline(always)]
    fn from(val: Intid) -> u8 {
        Intid::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Intstatus {
    #[doc = "At least one interrupt is pending."]
    AT_LEAST_ONE_INTERRU = 0x0,
    #[doc = "No interrupt is pending."]
    NO_INTERRUPT_IS_PEND = 0x01,
}
impl Intstatus {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Intstatus {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Intstatus {
    #[inline(always)]
    fn from(val: u8) -> Intstatus {
        Intstatus::from_bits(val)
    }
}
impl From<Intstatus> for u8 {
    #[inline(always)]
    fn from(val: Intstatus) -> u8 {
        Intstatus::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Irdaen {
    #[doc = "IrDA mode is disabled, USARTn acts as a standard USART."]
    IRDA_MODE_IS_DISABLE = 0x0,
    #[doc = "IrDA mode is enabled."]
    IRDA_MODE_IS_ENABLED = 0x01,
}
impl Irdaen {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Irdaen {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Irdaen {
    #[inline(always)]
    fn from(val: u8) -> Irdaen {
        Irdaen::from_bits(val)
    }
}
impl From<Irdaen> for u8 {
    #[inline(always)]
    fn from(val: Irdaen) -> u8 {
        Irdaen::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Irdainv {
    #[doc = "The serial input is not inverted."]
    INVERTED = 0x0,
    #[doc = "The serial input is inverted. This has no effect on the serial output."]
    NOT_INVERTED = 0x01,
}
impl Irdainv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Irdainv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Irdainv {
    #[inline(always)]
    fn from(val: u8) -> Irdainv {
        Irdainv::from_bits(val)
    }
}
impl From<Irdainv> for u8 {
    #[inline(always)]
    fn from(val: Irdainv) -> u8 {
        Irdainv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum LcrPe {
    #[doc = "Disable parity generation and checking."]
    DISABLE_PARITY_GENER = 0x0,
    #[doc = "Enable parity generation and checking."]
    ENABLE_PARITY_GENERA = 0x01,
}
impl LcrPe {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> LcrPe {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for LcrPe {
    #[inline(always)]
    fn from(val: u8) -> LcrPe {
        LcrPe::from_bits(val)
    }
}
impl From<LcrPe> for u8 {
    #[inline(always)]
    fn from(val: LcrPe) -> u8 {
        LcrPe::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Mode {
    #[doc = "Mode 0."]
    MODE_0 = 0x0,
    #[doc = "Mode 1."]
    MODE_1 = 0x01,
}
impl Mode {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Mode {
        unsafe { core::mem::transmute(val & 0x01) }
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
pub enum Nackdis {
    #[doc = "A NACK response is enabled."]
    ENABLED = 0x0,
    #[doc = "A NACK response is inhibited."]
    DISABLED = 0x01,
}
impl Nackdis {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Nackdis {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Nackdis {
    #[inline(always)]
    fn from(val: u8) -> Nackdis {
        Nackdis::from_bits(val)
    }
}
impl From<Nackdis> for u8 {
    #[inline(always)]
    fn from(val: Nackdis) -> u8 {
        Nackdis::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Oinv {
    #[doc = "The direction control pin will be driven to logic 0 when the transmitter has data to be sent. It will be driven to logic 1 after the last bit of data has been transmitted."]
    LOW = 0x0,
    #[doc = "The direction control pin will be driven to logic 1 when the transmitter has data to be sent. It will be driven to logic 0 after the last bit of data has been transmitted."]
    HIGH = 0x01,
}
impl Oinv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Oinv {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Oinv {
    #[inline(always)]
    fn from(val: u8) -> Oinv {
        Oinv::from_bits(val)
    }
}
impl From<Oinv> for u8 {
    #[inline(always)]
    fn from(val: Oinv) -> u8 {
        Oinv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Protsel {
    #[doc = "T = 0"]
    T_EQ_0 = 0x0,
    #[doc = "T = 1"]
    T_EQ_1 = 0x01,
}
impl Protsel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Protsel {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Protsel {
    #[inline(always)]
    fn from(val: u8) -> Protsel {
        Protsel::from_bits(val)
    }
}
impl From<Protsel> for u8 {
    #[inline(always)]
    fn from(val: Protsel) -> u8 {
        Protsel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Ps {
    #[doc = "Odd parity. Number of 1s in the transmitted character and the attached parity bit will be odd."]
    ODD_PARITY_NUMBER_O = 0x0,
    #[doc = "Even Parity. Number of 1s in the transmitted character and the attached parity bit will be even."]
    EVEN_PARITY_NUMBER = 0x01,
    #[doc = "Forced 1 stick parity."]
    FORCED_1_STICK_PARIT = 0x02,
    #[doc = "Forced 0 stick parity."]
    FORCED_0_STICK_PARIT = 0x03,
}
impl Ps {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Ps {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Ps {
    #[inline(always)]
    fn from(val: u8) -> Ps {
        Ps::from_bits(val)
    }
}
impl From<Ps> for u8 {
    #[inline(always)]
    fn from(val: Ps) -> u8 {
        Ps::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pulsediv {
    #[doc = "3 / (16 x baud rate)"]
    _3_DIV_16_X_BAUD_RATE = 0x0,
    #[doc = "2 x TPCLK"]
    _2_X_TPCLK = 0x01,
    #[doc = "4 x TPCLK"]
    _4_X_TPCLK = 0x02,
    #[doc = "8 x TPCLK"]
    _8_X_TPCLK = 0x03,
    #[doc = "16 x TPCLK"]
    _16_X_TPCLK = 0x04,
    #[doc = "32 x TPCLK"]
    _32_X_TPCLK = 0x05,
    #[doc = "64 x TPCLK"]
    _64_X_TPCLK = 0x06,
    #[doc = "128 x TPCLK"]
    _128_X_TPCLK = 0x07,
}
impl Pulsediv {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pulsediv {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pulsediv {
    #[inline(always)]
    fn from(val: u8) -> Pulsediv {
        Pulsediv::from_bits(val)
    }
}
impl From<Pulsediv> for u8 {
    #[inline(always)]
    fn from(val: Pulsediv) -> u8 {
        Pulsediv::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Rbrinten {
    #[doc = "Disable the RDA interrupt."]
    DISABLE_THE_RDA_INTE = 0x0,
    #[doc = "Enable the RDA interrupt."]
    ENABLE_THE_RDA_INTER = 0x01,
}
impl Rbrinten {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Rbrinten {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Rbrinten {
    #[inline(always)]
    fn from(val: u8) -> Rbrinten {
        Rbrinten::from_bits(val)
    }
}
impl From<Rbrinten> for u8 {
    #[inline(always)]
    fn from(val: Rbrinten) -> u8 {
        Rbrinten::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Rdr {
    #[doc = "RBR is empty."]
    RBR_IS_EMPTY = 0x0,
    #[doc = "RBR contains valid data."]
    RBR_CONTAINS_VALID_D = 0x01,
}
impl Rdr {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Rdr {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Rdr {
    #[inline(always)]
    fn from(val: u8) -> Rdr {
        Rdr::from_bits(val)
    }
}
impl From<Rdr> for u8 {
    #[inline(always)]
    fn from(val: Rdr) -> u8 {
        Rdr::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Rxdis {
    #[doc = "The receiver is enabled."]
    THE_RECEIVER_IS_ENAB = 0x0,
    #[doc = "The receiver is disabled."]
    THE_RECEIVER_IS_DISA = 0x01,
}
impl Rxdis {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Rxdis {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Rxdis {
    #[inline(always)]
    fn from(val: u8) -> Rxdis {
        Rxdis::from_bits(val)
    }
}
impl From<Rxdis> for u8 {
    #[inline(always)]
    fn from(val: Rxdis) -> u8 {
        Rxdis::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Rxfifores {
    #[doc = "No impact on either of USART FIFOs."]
    NO_IMPACT = 0x0,
    #[doc = "Writing a logic 1 to FCR\\[1\\] will clear all bytes in USART Rx FIFO, reset the pointer logic. This bit is self-clearing."]
    CLEAR = 0x01,
}
impl Rxfifores {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Rxfifores {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Rxfifores {
    #[inline(always)]
    fn from(val: u8) -> Rxfifores {
        Rxfifores::from_bits(val)
    }
}
impl From<Rxfifores> for u8 {
    #[inline(always)]
    fn from(val: Rxfifores) -> u8 {
        Rxfifores::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Rxtl {
    #[doc = "Trigger level 0 (1 character or 0x01)."]
    TRIGGER_LEVEL_0_1_C = 0x0,
    #[doc = "Trigger level 1 (4 characters or 0x04)."]
    TRIGGER_LEVEL_1_4_C = 0x01,
    #[doc = "Trigger level 2 (8 characters or 0x08)."]
    TRIGGER_LEVEL_2_8_C = 0x02,
    #[doc = "Trigger level 3 (14 characters or 0x0E)."]
    TRIGGER_LEVEL_3_14 = 0x03,
}
impl Rxtl {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Rxtl {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Rxtl {
    #[inline(always)]
    fn from(val: u8) -> Rxtl {
        Rxtl::from_bits(val)
    }
}
impl From<Rxtl> for u8 {
    #[inline(always)]
    fn from(val: Rxtl) -> u8 {
        Rxtl::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Sbs {
    #[doc = "1 stop bit."]
    _1_STOP_BIT = 0x0,
    #[doc = "2 stop bits (1.5 if LCR\\[1:0\\]=00)."]
    _2_STOP_BITS_1_5_IF = 0x01,
}
impl Sbs {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Sbs {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Sbs {
    #[inline(always)]
    fn from(val: u8) -> Sbs {
        Sbs::from_bits(val)
    }
}
impl From<Sbs> for u8 {
    #[inline(always)]
    fn from(val: Sbs) -> u8 {
        Sbs::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Sel {
    #[doc = "If direction control is enabled (bit DCTRL = 1), pin RTS is used for direction control."]
    RTS = 0x0,
    #[doc = "If direction control is enabled (bit DCTRL = 1), pin DTR is used for direction control."]
    DTR = 0x01,
}
impl Sel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Sel {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Sel {
    #[inline(always)]
    fn from(val: u8) -> Sel {
        Sel::from_bits(val)
    }
}
impl From<Sel> for u8 {
    #[inline(always)]
    fn from(val: Sel) -> u8 {
        Sel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Ssdis {
    #[doc = "Send start and stop bits as in other modes."]
    SEND_START_AND_STOP = 0x0,
    #[doc = "Do not send start/stop bits."]
    DO_NOT_SEND_STARTSTOP = 0x01,
}
impl Ssdis {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Ssdis {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Ssdis {
    #[inline(always)]
    fn from(val: u8) -> Ssdis {
        Ssdis::from_bits(val)
    }
}
impl From<Ssdis> for u8 {
    #[inline(always)]
    fn from(val: Ssdis) -> u8 {
        Ssdis::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Start {
    #[doc = "Auto-baud stop (auto-baud is not running)."]
    STOP = 0x0,
    #[doc = "Auto-baud start (auto-baud is running). Auto-baud run bit. This bit is automatically cleared after auto-baud completion."]
    START = 0x01,
}
impl Start {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Start {
        unsafe { core::mem::transmute(val & 0x01) }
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
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Temt {
    #[doc = "THR and/or the TSR contains valid data."]
    VALID_D = 0x0,
    #[doc = "THR and the TSR are empty."]
    EMPTY = 0x01,
}
impl Temt {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Temt {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Temt {
    #[inline(always)]
    fn from(val: u8) -> Temt {
        Temt::from_bits(val)
    }
}
impl From<Temt> for u8 {
    #[inline(always)]
    fn from(val: Temt) -> u8 {
        Temt::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Thre {
    #[doc = "THR contains valid data."]
    THR_CONTAINS_VALID_D = 0x0,
    #[doc = "THR is empty."]
    THR_IS_EMPTY = 0x01,
}
impl Thre {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Thre {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Thre {
    #[inline(always)]
    fn from(val: u8) -> Thre {
        Thre::from_bits(val)
    }
}
impl From<Thre> for u8 {
    #[inline(always)]
    fn from(val: Thre) -> u8 {
        Thre::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Tsbypass {
    #[doc = "The input clock is synchronized prior to being used in clock edge detection logic"]
    SYNC = 0x0,
    #[doc = "The input clock is not synchronized prior to being used in clock edge detection logic. This allows for a high er input clock rate at the expense of potential metastability."]
    NOSYNC = 0x01,
}
impl Tsbypass {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Tsbypass {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Tsbypass {
    #[inline(always)]
    fn from(val: u8) -> Tsbypass {
        Tsbypass::from_bits(val)
    }
}
impl From<Tsbypass> for u8 {
    #[inline(always)]
    fn from(val: Tsbypass) -> u8 {
        Tsbypass::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Txfifores {
    #[doc = "No impact on either of USART FIFOs."]
    NO_IMPACT = 0x0,
    #[doc = "Writing a logic 1 to FCR\\[2\\] will clear all bytes in USART TX FIFO, reset the pointer logic. This bit is self-clearing."]
    CLEAR = 0x01,
}
impl Txfifores {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Txfifores {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Txfifores {
    #[inline(always)]
    fn from(val: u8) -> Txfifores {
        Txfifores::from_bits(val)
    }
}
impl From<Txfifores> for u8 {
    #[inline(always)]
    fn from(val: Txfifores) -> u8 {
        Txfifores::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Wls {
    #[doc = "5-bit character length."]
    _5_BIT = 0x0,
    #[doc = "6-bit character length."]
    _6_BIT = 0x01,
    #[doc = "7-bit character length."]
    _7_BIT = 0x02,
    #[doc = "8-bit character length."]
    _8_BIT = 0x03,
}
impl Wls {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Wls {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Wls {
    #[inline(always)]
    fn from(val: u8) -> Wls {
        Wls::from_bits(val)
    }
}
impl From<Wls> for u8 {
    #[inline(always)]
    fn from(val: Wls) -> u8 {
        Wls::to_bits(val)
    }
}

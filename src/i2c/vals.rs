#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum EnaScl {
    #[doc = "When this bit is cleared to 0, the SCL output will be forced high when the module is in monitor mode. As described above, this will prevent the module from having any control over the I2C clock line."]
    HIGH = 0x0,
    #[doc = "When this bit is set, the I2C module may exercise the same control over the clock line that it would in normal operation. This means that, acting as a slave peripheral, the I2C module can stretch the clock line (hold it low) until it has had time to respond to an I2C interrupt.\\[1\\]"]
    NORMAL = 0x01,
}
impl EnaScl {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> EnaScl {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for EnaScl {
    #[inline(always)]
    fn from(val: u8) -> EnaScl {
        EnaScl::from_bits(val)
    }
}
impl From<EnaScl> for u8 {
    #[inline(always)]
    fn from(val: EnaScl) -> u8 {
        EnaScl::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum MatchAll {
    #[doc = "When this bit is cleared, an interrupt will only be generated when a match occurs to one of the (up-to) four address registers described above. That is, the module will respond as a normal slave as far as address-recognition is concerned."]
    MATCH = 0x0,
    #[doc = "When this bit is set to 1 and the I2C is in monitor mode, an interrupt will be generated on ANY address received. This will enable the part to monitor all traffic on the bus."]
    ANYADDRESS = 0x01,
}
impl MatchAll {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> MatchAll {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for MatchAll {
    #[inline(always)]
    fn from(val: u8) -> MatchAll {
        MatchAll::from_bits(val)
    }
}
impl From<MatchAll> for u8 {
    #[inline(always)]
    fn from(val: MatchAll) -> u8 {
        MatchAll::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum MmEna {
    #[doc = "Monitor mode disabled."]
    MONITOR_MODE_DISABLE = 0x0,
    #[doc = "The I2C module will enter monitor mode. In this mode the SDA output will be forced high. This will prevent the I2C module from outputting data of any kind (including ACK) onto the I 2C data bus. Depending on the state of the ENA_SCL bit, the output may be also forced high, preventing the module from having control over the I2C clock line."]
    THE_I2C_MODULE_WILL = 0x01,
}
impl MmEna {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> MmEna {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for MmEna {
    #[inline(always)]
    fn from(val: u8) -> MmEna {
        MmEna::from_bits(val)
    }
}
impl From<MmEna> for u8 {
    #[inline(always)]
    fn from(val: MmEna) -> u8 {
        MmEna::to_bits(val)
    }
}

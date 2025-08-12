#[doc = "I2C Slave Address Register. Contains the 7-bit slave address for operation of the I2C interface in slave mode, and is not used in master mode. The least significant bit determines whether a slave responds to the General Call address."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Adr(pub u32);
impl Adr {
    #[doc = "General Call enable bit."]
    #[must_use]
    #[inline(always)]
    pub const fn gc(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "General Call enable bit."]
    #[inline(always)]
    pub const fn set_gc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "The I2C device address for slave mode."]
    #[must_use]
    #[inline(always)]
    pub const fn address(&self) -> u8 {
        let val = (self.0 >> 1usize) & 0x7f;
        val as u8
    }
    #[doc = "The I2C device address for slave mode."]
    #[inline(always)]
    pub const fn set_address(&mut self, val: u8) {
        self.0 = (self.0 & !(0x7f << 1usize)) | (((val as u32) & 0x7f) << 1usize);
    }
}
impl Default for Adr {
    #[inline(always)]
    fn default() -> Adr {
        Adr(0)
    }
}
impl core::fmt::Debug for Adr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Adr")
            .field("gc", &self.gc())
            .field("address", &self.address())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Adr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Adr {{ gc: {=bool:?}, address: {=u8:?} }}",
            self.gc(),
            self.address()
        )
    }
}
#[doc = "I2C Slave Address Register 0. Contains the 7-bit slave address for operation of the I2C interface in slave mode, and is not used in master mode. The least significant bit determines whether a slave responds to the General Call address."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Adr0(pub u32);
impl Adr0 {
    #[doc = "General Call enable bit."]
    #[must_use]
    #[inline(always)]
    pub const fn gc(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "General Call enable bit."]
    #[inline(always)]
    pub const fn set_gc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "The I2C device address for slave mode."]
    #[must_use]
    #[inline(always)]
    pub const fn address(&self) -> u8 {
        let val = (self.0 >> 1usize) & 0x7f;
        val as u8
    }
    #[doc = "The I2C device address for slave mode."]
    #[inline(always)]
    pub const fn set_address(&mut self, val: u8) {
        self.0 = (self.0 & !(0x7f << 1usize)) | (((val as u32) & 0x7f) << 1usize);
    }
}
impl Default for Adr0 {
    #[inline(always)]
    fn default() -> Adr0 {
        Adr0(0)
    }
}
impl core::fmt::Debug for Adr0 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Adr0")
            .field("gc", &self.gc())
            .field("address", &self.address())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Adr0 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Adr0 {{ gc: {=bool:?}, address: {=u8:?} }}",
            self.gc(),
            self.address()
        )
    }
}
#[doc = "I2C Control Clear Register. When a one is written to a bit of this register, the corresponding bit in the I2C control register is cleared. Writing a zero has no effect on the corresponding bit in the I2C control register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Conclr(pub u32);
impl Conclr {
    #[doc = "Assert acknowledge Clear bit."]
    #[must_use]
    #[inline(always)]
    pub const fn aac(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Assert acknowledge Clear bit."]
    #[inline(always)]
    pub const fn set_aac(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "I2C interrupt Clear bit."]
    #[must_use]
    #[inline(always)]
    pub const fn sic(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "I2C interrupt Clear bit."]
    #[inline(always)]
    pub const fn set_sic(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "START flag Clear bit."]
    #[must_use]
    #[inline(always)]
    pub const fn stac(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "START flag Clear bit."]
    #[inline(always)]
    pub const fn set_stac(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "I2C interface Disable bit."]
    #[must_use]
    #[inline(always)]
    pub const fn i2enc(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "I2C interface Disable bit."]
    #[inline(always)]
    pub const fn set_i2enc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
}
impl Default for Conclr {
    #[inline(always)]
    fn default() -> Conclr {
        Conclr(0)
    }
}
impl core::fmt::Debug for Conclr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Conclr")
            .field("aac", &self.aac())
            .field("sic", &self.sic())
            .field("stac", &self.stac())
            .field("i2enc", &self.i2enc())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Conclr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Conclr {{ aac: {=bool:?}, sic: {=bool:?}, stac: {=bool:?}, i2enc: {=bool:?} }}",
            self.aac(),
            self.sic(),
            self.stac(),
            self.i2enc()
        )
    }
}
#[doc = "I2C Control Set Register. When a one is written to a bit of this register, the corresponding bit in the I2C control register is set. Writing a zero has no effect on the corresponding bit in the I2C control register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Conset(pub u32);
impl Conset {
    #[doc = "Assert acknowledge flag."]
    #[must_use]
    #[inline(always)]
    pub const fn aa(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Assert acknowledge flag."]
    #[inline(always)]
    pub const fn set_aa(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "I2C interrupt flag."]
    #[must_use]
    #[inline(always)]
    pub const fn si(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "I2C interrupt flag."]
    #[inline(always)]
    pub const fn set_si(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "STOP flag."]
    #[must_use]
    #[inline(always)]
    pub const fn sto(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "STOP flag."]
    #[inline(always)]
    pub const fn set_sto(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "START flag."]
    #[must_use]
    #[inline(always)]
    pub const fn sta(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "START flag."]
    #[inline(always)]
    pub const fn set_sta(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "I2C interface enable."]
    #[must_use]
    #[inline(always)]
    pub const fn i2en(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "I2C interface enable."]
    #[inline(always)]
    pub const fn set_i2en(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
}
impl Default for Conset {
    #[inline(always)]
    fn default() -> Conset {
        Conset(0)
    }
}
impl core::fmt::Debug for Conset {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Conset")
            .field("aa", &self.aa())
            .field("si", &self.si())
            .field("sto", &self.sto())
            .field("sta", &self.sta())
            .field("i2en", &self.i2en())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Conset {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Conset {{ aa: {=bool:?}, si: {=bool:?}, sto: {=bool:?}, sta: {=bool:?}, i2en: {=bool:?} }}",
            self.aa(),
            self.si(),
            self.sto(),
            self.sta(),
            self.i2en()
        )
    }
}
#[doc = "I2C Data Register. During master or slave transmit mode, data to be transmitted is written to this register. During master or slave receive mode, data that has been received may be read from this register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dat(pub u32);
impl Dat {
    #[doc = "This register holds data values that have been received or are to be transmitted."]
    #[must_use]
    #[inline(always)]
    pub const fn data(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "This register holds data values that have been received or are to be transmitted."]
    #[inline(always)]
    pub const fn set_data(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
}
impl Default for Dat {
    #[inline(always)]
    fn default() -> Dat {
        Dat(0)
    }
}
impl core::fmt::Debug for Dat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Dat").field("data", &self.data()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Dat {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Dat {{ data: {=u8:?} }}", self.data())
    }
}
#[doc = "Data buffer register. The contents of the 8 MSBs of the I2DAT shift register will be transferred to the DATA_BUFFER automatically after every nine bits (8 bits of data plus ACK or NACK) has been received on the bus."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct DataBuffer(pub u32);
impl DataBuffer {
    #[doc = "This register holds contents of the 8 MSBs of the DAT shift register."]
    #[must_use]
    #[inline(always)]
    pub const fn data(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "This register holds contents of the 8 MSBs of the DAT shift register."]
    #[inline(always)]
    pub const fn set_data(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
}
impl Default for DataBuffer {
    #[inline(always)]
    fn default() -> DataBuffer {
        DataBuffer(0)
    }
}
impl core::fmt::Debug for DataBuffer {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DataBuffer")
            .field("data", &self.data())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for DataBuffer {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "DataBuffer {{ data: {=u8:?} }}", self.data())
    }
}
#[doc = "I2C Slave address mask register. This mask register is associated with I2ADR0 to determine an address match. The mask register has no effect when comparing to the General Call address (0000000)."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mask(pub u32);
impl Mask {
    #[doc = "Mask bits."]
    #[must_use]
    #[inline(always)]
    pub const fn mask(&self) -> u8 {
        let val = (self.0 >> 1usize) & 0x7f;
        val as u8
    }
    #[doc = "Mask bits."]
    #[inline(always)]
    pub const fn set_mask(&mut self, val: u8) {
        self.0 = (self.0 & !(0x7f << 1usize)) | (((val as u32) & 0x7f) << 1usize);
    }
}
impl Default for Mask {
    #[inline(always)]
    fn default() -> Mask {
        Mask(0)
    }
}
impl core::fmt::Debug for Mask {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Mask").field("mask", &self.mask()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Mask {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Mask {{ mask: {=u8:?} }}", self.mask())
    }
}
#[doc = "Monitor mode control register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mmctrl(pub u32);
impl Mmctrl {
    #[doc = "Monitor mode enable."]
    #[must_use]
    #[inline(always)]
    pub const fn mm_ena(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Monitor mode enable."]
    #[inline(always)]
    pub const fn set_mm_ena(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "SCL output enable."]
    #[must_use]
    #[inline(always)]
    pub const fn ena_scl(&self) -> super::vals::EnaScl {
        let val = (self.0 >> 1usize) & 0x01;
        super::vals::EnaScl::from_bits(val as u8)
    }
    #[doc = "SCL output enable."]
    #[inline(always)]
    pub const fn set_ena_scl(&mut self, val: super::vals::EnaScl) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val.to_bits() as u32) & 0x01) << 1usize);
    }
    #[doc = "Select interrupt register match."]
    #[must_use]
    #[inline(always)]
    pub const fn match_all(&self) -> super::vals::MatchAll {
        let val = (self.0 >> 2usize) & 0x01;
        super::vals::MatchAll::from_bits(val as u8)
    }
    #[doc = "Select interrupt register match."]
    #[inline(always)]
    pub const fn set_match_all(&mut self, val: super::vals::MatchAll) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val.to_bits() as u32) & 0x01) << 2usize);
    }
}
impl Default for Mmctrl {
    #[inline(always)]
    fn default() -> Mmctrl {
        Mmctrl(0)
    }
}
impl core::fmt::Debug for Mmctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Mmctrl")
            .field("mm_ena", &self.mm_ena())
            .field("ena_scl", &self.ena_scl())
            .field("match_all", &self.match_all())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Mmctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Mmctrl {{ mm_ena: {=bool:?}, ena_scl: {:?}, match_all: {:?} }}",
            self.mm_ena(),
            self.ena_scl(),
            self.match_all()
        )
    }
}
#[doc = "SCH Duty Cycle Register High Half Word. Determines the high time of the I2C clock."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sclh(pub u32);
impl Sclh {
    #[doc = "Count for SCL HIGH time period selection."]
    #[must_use]
    #[inline(always)]
    pub const fn sclh(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Count for SCL HIGH time period selection."]
    #[inline(always)]
    pub const fn set_sclh(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
}
impl Default for Sclh {
    #[inline(always)]
    fn default() -> Sclh {
        Sclh(0)
    }
}
impl core::fmt::Debug for Sclh {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sclh").field("sclh", &self.sclh()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sclh {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Sclh {{ sclh: {=u16:?} }}", self.sclh())
    }
}
#[doc = "SCL Duty Cycle Register Low Half Word. Determines the low time of the I2C clock. I2nSCLL and I2nSCLH together determine the clock frequency generated by an I2C master and certain times used in slave mode."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Scll(pub u32);
impl Scll {
    #[doc = "Count for SCL low time period selection."]
    #[must_use]
    #[inline(always)]
    pub const fn scll(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Count for SCL low time period selection."]
    #[inline(always)]
    pub const fn set_scll(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
}
impl Default for Scll {
    #[inline(always)]
    fn default() -> Scll {
        Scll(0)
    }
}
impl core::fmt::Debug for Scll {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Scll").field("scll", &self.scll()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Scll {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Scll {{ scll: {=u16:?} }}", self.scll())
    }
}
#[doc = "I2C Status Register. During I2C operation, this register provides detailed status codes that allow software to determine the next action needed."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Stat(pub u32);
impl Stat {
    #[doc = "These bits give the actual status information about the I2C interface."]
    #[must_use]
    #[inline(always)]
    pub const fn status(&self) -> u8 {
        let val = (self.0 >> 3usize) & 0x1f;
        val as u8
    }
    #[doc = "These bits give the actual status information about the I2C interface."]
    #[inline(always)]
    pub const fn set_status(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 3usize)) | (((val as u32) & 0x1f) << 3usize);
    }
}
impl Default for Stat {
    #[inline(always)]
    fn default() -> Stat {
        Stat(0)
    }
}
impl core::fmt::Debug for Stat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Stat")
            .field("status", &self.status())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Stat {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Stat {{ status: {=u8:?} }}", self.status())
    }
}

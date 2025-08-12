#[doc = "EEPROM 24-bit BIST signature register"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Eemssig(pub u32);
impl Eemssig {
    #[doc = "BIST 16-bit signature calculated from only the data bytes"]
    #[must_use]
    #[inline(always)]
    pub const fn data_sig(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "BIST 16-bit signature calculated from only the data bytes"]
    #[inline(always)]
    pub const fn set_data_sig(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
    #[doc = "BIST 16-bit signature calculated from only the parity bits of the data bytes"]
    #[must_use]
    #[inline(always)]
    pub const fn parity_sig(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0xffff;
        val as u16
    }
    #[doc = "BIST 16-bit signature calculated from only the parity bits of the data bytes"]
    #[inline(always)]
    pub const fn set_parity_sig(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
    }
}
impl Default for Eemssig {
    #[inline(always)]
    fn default() -> Eemssig {
        Eemssig(0)
    }
}
impl core::fmt::Debug for Eemssig {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Eemssig")
            .field("data_sig", &self.data_sig())
            .field("parity_sig", &self.parity_sig())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Eemssig {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Eemssig {{ data_sig: {=u16:?}, parity_sig: {=u16:?} }}",
            self.data_sig(),
            self.parity_sig()
        )
    }
}
#[doc = "EEPROM BIST start address register"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Eemsstart(pub u32);
impl Eemsstart {
    #[doc = "BIST start address: Bit 0 is fixed zero since only even addresses are allowed."]
    #[must_use]
    #[inline(always)]
    pub const fn starta(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x3fff;
        val as u16
    }
    #[doc = "BIST start address: Bit 0 is fixed zero since only even addresses are allowed."]
    #[inline(always)]
    pub const fn set_starta(&mut self, val: u16) {
        self.0 = (self.0 & !(0x3fff << 0usize)) | (((val as u32) & 0x3fff) << 0usize);
    }
}
impl Default for Eemsstart {
    #[inline(always)]
    fn default() -> Eemsstart {
        Eemsstart(0)
    }
}
impl core::fmt::Debug for Eemsstart {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Eemsstart")
            .field("starta", &self.starta())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Eemsstart {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Eemsstart {{ starta: {=u16:?} }}", self.starta())
    }
}
#[doc = "EEPROM BIST stop address register"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Eemsstop(pub u32);
impl Eemsstop {
    #[doc = "BIST stop address: Bit 0 is fixed zero since only even addresses are allowed."]
    #[must_use]
    #[inline(always)]
    pub const fn stopa(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x3fff;
        val as u16
    }
    #[doc = "BIST stop address: Bit 0 is fixed zero since only even addresses are allowed."]
    #[inline(always)]
    pub const fn set_stopa(&mut self, val: u16) {
        self.0 = (self.0 & !(0x3fff << 0usize)) | (((val as u32) & 0x3fff) << 0usize);
    }
    #[doc = "BIST device select bit 0: the BIST signature is generated over the total memory space. Singe pages are interleaved over the EEPROM devices when multiple devices are used, the signature is generated over memory of multiple devices. 1: the BIST signature is generated only over a memory range located on a single EEPROM device. Therefore the internal address generation is done such that the address' CS bits are kept stable to select only the same device. The address' MSB and LSB bits are used to step through the memory range specified by the start and stop address fields. Note: if this bit is set the start and stop address fields must be programmed such that they both address the same EEPROM device. Therefore the address' CS bits in both the start and stop address must be the same."]
    #[must_use]
    #[inline(always)]
    pub const fn devsel(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "BIST device select bit 0: the BIST signature is generated over the total memory space. Singe pages are interleaved over the EEPROM devices when multiple devices are used, the signature is generated over memory of multiple devices. 1: the BIST signature is generated only over a memory range located on a single EEPROM device. Therefore the internal address generation is done such that the address' CS bits are kept stable to select only the same device. The address' MSB and LSB bits are used to step through the memory range specified by the start and stop address fields. Note: if this bit is set the start and stop address fields must be programmed such that they both address the same EEPROM device. Therefore the address' CS bits in both the start and stop address must be the same."]
    #[inline(always)]
    pub const fn set_devsel(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
    #[doc = "BIST start bit Setting this bit will start the BIST. This bit is self-clearing."]
    #[must_use]
    #[inline(always)]
    pub const fn strtbist(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "BIST start bit Setting this bit will start the BIST. This bit is self-clearing."]
    #[inline(always)]
    pub const fn set_strtbist(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Eemsstop {
    #[inline(always)]
    fn default() -> Eemsstop {
        Eemsstop(0)
    }
}
impl core::fmt::Debug for Eemsstop {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Eemsstop")
            .field("stopa", &self.stopa())
            .field("devsel", &self.devsel())
            .field("strtbist", &self.strtbist())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Eemsstop {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Eemsstop {{ stopa: {=u16:?}, devsel: {=bool:?}, strtbist: {=bool:?} }}",
            self.stopa(),
            self.devsel(),
            self.strtbist()
        )
    }
}
#[doc = "Flash memory access time configuration register"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Flashcfg(pub u32);
impl Flashcfg {
    #[doc = "Flash memory access time. FLASHTIM +1 is equal to the number of system clocks used for flash access."]
    #[must_use]
    #[inline(always)]
    pub const fn flashtim(&self) -> super::vals::Flashtim {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::Flashtim::from_bits(val as u8)
    }
    #[doc = "Flash memory access time. FLASHTIM +1 is equal to the number of system clocks used for flash access."]
    #[inline(always)]
    pub const fn set_flashtim(&mut self, val: super::vals::Flashtim) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
    }
}
impl Default for Flashcfg {
    #[inline(always)]
    fn default() -> Flashcfg {
        Flashcfg(0)
    }
}
impl core::fmt::Debug for Flashcfg {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Flashcfg")
            .field("flashtim", &self.flashtim())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Flashcfg {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Flashcfg {{ flashtim: {:?} }}", self.flashtim())
    }
}
#[doc = "Signature start address register"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fmsstart(pub u32);
impl Fmsstart {
    #[doc = "Signature generation start address (corresponds to AHB byte address bits\\[20:4\\])."]
    #[must_use]
    #[inline(always)]
    pub const fn start(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x0001_ffff;
        val as u32
    }
    #[doc = "Signature generation start address (corresponds to AHB byte address bits\\[20:4\\])."]
    #[inline(always)]
    pub const fn set_start(&mut self, val: u32) {
        self.0 = (self.0 & !(0x0001_ffff << 0usize)) | (((val as u32) & 0x0001_ffff) << 0usize);
    }
}
impl Default for Fmsstart {
    #[inline(always)]
    fn default() -> Fmsstart {
        Fmsstart(0)
    }
}
impl core::fmt::Debug for Fmsstart {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Fmsstart")
            .field("start", &self.start())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Fmsstart {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Fmsstart {{ start: {=u32:?} }}", self.start())
    }
}
#[doc = "Signature stop-address register"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fmsstop(pub u32);
impl Fmsstop {
    #[doc = "BIST stop address divided by 16 (corresponds to AHB byte address \\[20:4\\])."]
    #[must_use]
    #[inline(always)]
    pub const fn stop(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x0001_ffff;
        val as u32
    }
    #[doc = "BIST stop address divided by 16 (corresponds to AHB byte address \\[20:4\\])."]
    #[inline(always)]
    pub const fn set_stop(&mut self, val: u32) {
        self.0 = (self.0 & !(0x0001_ffff << 0usize)) | (((val as u32) & 0x0001_ffff) << 0usize);
    }
    #[doc = "Start control bit for signature generation."]
    #[must_use]
    #[inline(always)]
    pub const fn sig_start(&self) -> super::vals::SigStart {
        let val = (self.0 >> 17usize) & 0x01;
        super::vals::SigStart::from_bits(val as u8)
    }
    #[doc = "Start control bit for signature generation."]
    #[inline(always)]
    pub const fn set_sig_start(&mut self, val: super::vals::SigStart) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val.to_bits() as u32) & 0x01) << 17usize);
    }
}
impl Default for Fmsstop {
    #[inline(always)]
    fn default() -> Fmsstop {
        Fmsstop(0)
    }
}
impl core::fmt::Debug for Fmsstop {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Fmsstop")
            .field("stop", &self.stop())
            .field("sig_start", &self.sig_start())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Fmsstop {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Fmsstop {{ stop: {=u32:?}, sig_start: {:?} }}",
            self.stop(),
            self.sig_start()
        )
    }
}
#[doc = "Signature generation status register"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fmstat(pub u32);
impl Fmstat {
    #[doc = "When 1, a previously started signature generation has completed. See FMSTATCLR register description for clearing this flag."]
    #[must_use]
    #[inline(always)]
    pub const fn sig_done(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "When 1, a previously started signature generation has completed. See FMSTATCLR register description for clearing this flag."]
    #[inline(always)]
    pub const fn set_sig_done(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
}
impl Default for Fmstat {
    #[inline(always)]
    fn default() -> Fmstat {
        Fmstat(0)
    }
}
impl core::fmt::Debug for Fmstat {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Fmstat")
            .field("sig_done", &self.sig_done())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Fmstat {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Fmstat {{ sig_done: {=bool:?} }}", self.sig_done())
    }
}
#[doc = "Signature generation status clear register"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fmstatclr(pub u32);
impl Fmstatclr {
    #[doc = "Writing a 1 to this bits clears the signature generation completion flag (SIG_DONE) in the FMSTAT register."]
    #[must_use]
    #[inline(always)]
    pub const fn sig_done_clr(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Writing a 1 to this bits clears the signature generation completion flag (SIG_DONE) in the FMSTAT register."]
    #[inline(always)]
    pub const fn set_sig_done_clr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
}
impl Default for Fmstatclr {
    #[inline(always)]
    fn default() -> Fmstatclr {
        Fmstatclr(0)
    }
}
impl core::fmt::Debug for Fmstatclr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Fmstatclr")
            .field("sig_done_clr", &self.sig_done_clr())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Fmstatclr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Fmstatclr {{ sig_done_clr: {=bool:?} }}",
            self.sig_done_clr()
        )
    }
}

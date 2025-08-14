#[doc = "Byte pin registers port 0; pins PIO0_0 to PIO0_31"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct B0(pub u8);
impl B0 {
    #[doc = "Read: state of the pin P0_n, regardless of direction, masking, or alternate function, except that pins configured as analog I/O always read as 0. Write: loads the pin's output bit."]
    #[must_use]
    #[inline(always)]
    pub const fn pbyte(&self) -> bool {
        let val = self.0 & 0x01;
        val != 0
    }
    #[doc = "Read: state of the pin P0_n, regardless of direction, masking, or alternate function, except that pins configured as analog I/O always read as 0. Write: loads the pin's output bit."]
    #[inline(always)]
    pub const fn set_pbyte(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01));
    }
}
impl Default for B0 {
    #[inline(always)]
    fn default() -> B0 {
        B0(0)
    }
}
impl core::fmt::Debug for B0 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("B0").field("pbyte", &self.pbyte()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for B0 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "B0 {{ pbyte: {=bool:?} }}", self.pbyte())
    }
}
#[doc = "Byte pin registers port 1"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct B1(pub u8);
impl B1 {
    #[doc = "Read: state of the pin P1_n, regardless of direction, masking, or alternate function, except that pins configured as analog I/O always read as 0. Write: loads the pin's output bit."]
    #[must_use]
    #[inline(always)]
    pub const fn pbyte(&self) -> bool {
        let val = self.0 & 0x01;
        val != 0
    }
    #[doc = "Read: state of the pin P1_n, regardless of direction, masking, or alternate function, except that pins configured as analog I/O always read as 0. Write: loads the pin's output bit."]
    #[inline(always)]
    pub const fn set_pbyte(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01));
    }
}
impl Default for B1 {
    #[inline(always)]
    fn default() -> B1 {
        B1(0)
    }
}
impl core::fmt::Debug for B1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("B1").field("pbyte", &self.pbyte()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for B1 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "B1 {{ pbyte: {=bool:?} }}", self.pbyte())
    }
}
#[doc = "Clear Pin Interrupt Enable Falling Edge / Active Level address"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cienf(pub u32);
impl Cienf {
    #[doc = "Ones written to this address clears bits in the IENF, thus disabling interrupts. Bit n clears bit n in the IENF register. 0 = No operation. 1 = LOW-active interrupt selected or falling edge interrupt disabled."]
    #[must_use]
    #[inline(always)]
    pub const fn cenaf(&self, n: usize) -> bool {
        assert!(n < 8usize);
        let offs = n;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Ones written to this address clears bits in the IENF, thus disabling interrupts. Bit n clears bit n in the IENF register. 0 = No operation. 1 = LOW-active interrupt selected or falling edge interrupt disabled."]
    #[inline(always)]
    pub const fn set_cenaf(&mut self, n: usize, val: bool) {
        assert!(n < 8usize);
        let offs = n;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Cienf {
    #[inline(always)]
    fn default() -> Cienf {
        Cienf(0)
    }
}
impl core::fmt::Debug for Cienf {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Cienf")
            .field("cenaf[0]", &self.cenaf(0usize))
            .field("cenaf[1]", &self.cenaf(1usize))
            .field("cenaf[2]", &self.cenaf(2usize))
            .field("cenaf[3]", &self.cenaf(3usize))
            .field("cenaf[4]", &self.cenaf(4usize))
            .field("cenaf[5]", &self.cenaf(5usize))
            .field("cenaf[6]", &self.cenaf(6usize))
            .field("cenaf[7]", &self.cenaf(7usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Cienf {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Cienf {{ cenaf[0]: {=bool:?}, cenaf[1]: {=bool:?}, cenaf[2]: {=bool:?}, cenaf[3]: {=bool:?}, cenaf[4]: {=bool:?}, cenaf[5]: {=bool:?}, cenaf[6]: {=bool:?}, cenaf[7]: {=bool:?} }}",
            self.cenaf(0usize),
            self.cenaf(1usize),
            self.cenaf(2usize),
            self.cenaf(3usize),
            self.cenaf(4usize),
            self.cenaf(5usize),
            self.cenaf(6usize),
            self.cenaf(7usize)
        )
    }
}
#[doc = "Clear Pin Interrupt Enable (Rising) register"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cienr(pub u32);
impl Cienr {
    #[doc = "Ones written to this address clear bits in the IENR, thus disabling the interrupts. Bit n clears bit n in the IENR register. 0 = No operation. 1 = Disable rising edge or level interrupt."]
    #[must_use]
    #[inline(always)]
    pub const fn cenrl(&self, n: usize) -> bool {
        assert!(n < 8usize);
        let offs = n;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Ones written to this address clear bits in the IENR, thus disabling the interrupts. Bit n clears bit n in the IENR register. 0 = No operation. 1 = Disable rising edge or level interrupt."]
    #[inline(always)]
    pub const fn set_cenrl(&mut self, n: usize, val: bool) {
        assert!(n < 8usize);
        let offs = n;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Cienr {
    #[inline(always)]
    fn default() -> Cienr {
        Cienr(0)
    }
}
impl core::fmt::Debug for Cienr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Cienr")
            .field("cenrl[0]", &self.cenrl(0usize))
            .field("cenrl[1]", &self.cenrl(1usize))
            .field("cenrl[2]", &self.cenrl(2usize))
            .field("cenrl[3]", &self.cenrl(3usize))
            .field("cenrl[4]", &self.cenrl(4usize))
            .field("cenrl[5]", &self.cenrl(5usize))
            .field("cenrl[6]", &self.cenrl(6usize))
            .field("cenrl[7]", &self.cenrl(7usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Cienr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Cienr {{ cenrl[0]: {=bool:?}, cenrl[1]: {=bool:?}, cenrl[2]: {=bool:?}, cenrl[3]: {=bool:?}, cenrl[4]: {=bool:?}, cenrl[5]: {=bool:?}, cenrl[6]: {=bool:?}, cenrl[7]: {=bool:?} }}",
            self.cenrl(0usize),
            self.cenrl(1usize),
            self.cenrl(2usize),
            self.cenrl(3usize),
            self.cenrl(4usize),
            self.cenrl(5usize),
            self.cenrl(6usize),
            self.cenrl(7usize)
        )
    }
}
#[doc = "Clear port 0/1"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Clr(pub u32);
impl Clr {
    #[doc = "Clear output bits: 0 = No operation. 1 = Clear output bit."]
    #[must_use]
    #[inline(always)]
    pub const fn p(&self, n: usize) -> bool {
        assert!(n < 32usize);
        let offs = n;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Clear output bits: 0 = No operation. 1 = Clear output bit."]
    #[inline(always)]
    pub const fn set_p(&mut self, n: usize, val: bool) {
        assert!(n < 32usize);
        let offs = n;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Clr {
    #[inline(always)]
    fn default() -> Clr {
        Clr(0)
    }
}
impl core::fmt::Debug for Clr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Clr")
            .field("p[0]", &self.p(0usize))
            .field("p[1]", &self.p(1usize))
            .field("p[2]", &self.p(2usize))
            .field("p[3]", &self.p(3usize))
            .field("p[4]", &self.p(4usize))
            .field("p[5]", &self.p(5usize))
            .field("p[6]", &self.p(6usize))
            .field("p[7]", &self.p(7usize))
            .field("p[8]", &self.p(8usize))
            .field("p[9]", &self.p(9usize))
            .field("p[10]", &self.p(10usize))
            .field("p[11]", &self.p(11usize))
            .field("p[12]", &self.p(12usize))
            .field("p[13]", &self.p(13usize))
            .field("p[14]", &self.p(14usize))
            .field("p[15]", &self.p(15usize))
            .field("p[16]", &self.p(16usize))
            .field("p[17]", &self.p(17usize))
            .field("p[18]", &self.p(18usize))
            .field("p[19]", &self.p(19usize))
            .field("p[20]", &self.p(20usize))
            .field("p[21]", &self.p(21usize))
            .field("p[22]", &self.p(22usize))
            .field("p[23]", &self.p(23usize))
            .field("p[24]", &self.p(24usize))
            .field("p[25]", &self.p(25usize))
            .field("p[26]", &self.p(26usize))
            .field("p[27]", &self.p(27usize))
            .field("p[28]", &self.p(28usize))
            .field("p[29]", &self.p(29usize))
            .field("p[30]", &self.p(30usize))
            .field("p[31]", &self.p(31usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Clr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Clr {{ p[0]: {=bool:?}, p[1]: {=bool:?}, p[2]: {=bool:?}, p[3]: {=bool:?}, p[4]: {=bool:?}, p[5]: {=bool:?}, p[6]: {=bool:?}, p[7]: {=bool:?}, p[8]: {=bool:?}, p[9]: {=bool:?}, p[10]: {=bool:?}, p[11]: {=bool:?}, p[12]: {=bool:?}, p[13]: {=bool:?}, p[14]: {=bool:?}, p[15]: {=bool:?}, p[16]: {=bool:?}, p[17]: {=bool:?}, p[18]: {=bool:?}, p[19]: {=bool:?}, p[20]: {=bool:?}, p[21]: {=bool:?}, p[22]: {=bool:?}, p[23]: {=bool:?}, p[24]: {=bool:?}, p[25]: {=bool:?}, p[26]: {=bool:?}, p[27]: {=bool:?}, p[28]: {=bool:?}, p[29]: {=bool:?}, p[30]: {=bool:?}, p[31]: {=bool:?} }}",
            self.p(0usize),
            self.p(1usize),
            self.p(2usize),
            self.p(3usize),
            self.p(4usize),
            self.p(5usize),
            self.p(6usize),
            self.p(7usize),
            self.p(8usize),
            self.p(9usize),
            self.p(10usize),
            self.p(11usize),
            self.p(12usize),
            self.p(13usize),
            self.p(14usize),
            self.p(15usize),
            self.p(16usize),
            self.p(17usize),
            self.p(18usize),
            self.p(19usize),
            self.p(20usize),
            self.p(21usize),
            self.p(22usize),
            self.p(23usize),
            self.p(24usize),
            self.p(25usize),
            self.p(26usize),
            self.p(27usize),
            self.p(28usize),
            self.p(29usize),
            self.p(30usize),
            self.p(31usize)
        )
    }
}
#[doc = "GPIO grouped interrupt control register"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ctrl(pub u32);
impl Ctrl {
    #[doc = "Group interrupt status. This bit is cleared by writing a one to it. Writing zero has no effect."]
    #[must_use]
    #[inline(always)]
    pub const fn int(&self) -> super::vals::Int {
        let val = self.0 & 0x01;
        super::vals::Int::from_bits(val as u8)
    }
    #[doc = "Group interrupt status. This bit is cleared by writing a one to it. Writing zero has no effect."]
    #[inline(always)]
    pub const fn set_int(&mut self, val: super::vals::Int) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01));
    }
    #[doc = "Combine enabled inputs for group interrupt"]
    #[must_use]
    #[inline(always)]
    pub const fn comb(&self) -> super::vals::Comb {
        let val = (self.0 >> 1usize) & 0x01;
        super::vals::Comb::from_bits(val as u8)
    }
    #[doc = "Combine enabled inputs for group interrupt"]
    #[inline(always)]
    pub const fn set_comb(&mut self, val: super::vals::Comb) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val.to_bits() as u32) & 0x01) << 1usize);
    }
    #[doc = "Group interrupt trigger"]
    #[must_use]
    #[inline(always)]
    pub const fn trig(&self) -> super::vals::Trig {
        let val = (self.0 >> 2usize) & 0x01;
        super::vals::Trig::from_bits(val as u8)
    }
    #[doc = "Group interrupt trigger"]
    #[inline(always)]
    pub const fn set_trig(&mut self, val: super::vals::Trig) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val.to_bits() as u32) & 0x01) << 2usize);
    }
}
impl Default for Ctrl {
    #[inline(always)]
    fn default() -> Ctrl {
        Ctrl(0)
    }
}
impl core::fmt::Debug for Ctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ctrl")
            .field("int", &self.int())
            .field("comb", &self.comb())
            .field("trig", &self.trig())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ctrl {{ int: {:?}, comb: {:?}, trig: {:?} }}",
            self.int(),
            self.comb(),
            self.trig()
        )
    }
}
#[doc = "Direction registers port 0/1"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dir(pub u32);
impl Dir {
    #[doc = "Selects pin direction for pin P0/1_n (bit 0 = P0/1_0, bit 1 = P0_1, ..., bit 31 = P0/1_31). 0 = input. 1 = output."]
    #[must_use]
    #[inline(always)]
    pub const fn p(&self, n: usize) -> bool {
        assert!(n < 32usize);
        let offs = n;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Selects pin direction for pin P0/1_n (bit 0 = P0/1_0, bit 1 = P0_1, ..., bit 31 = P0/1_31). 0 = input. 1 = output."]
    #[inline(always)]
    pub const fn set_p(&mut self, n: usize, val: bool) {
        assert!(n < 32usize);
        let offs = n;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Dir {
    #[inline(always)]
    fn default() -> Dir {
        Dir(0)
    }
}
impl core::fmt::Debug for Dir {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Dir")
            .field("p[0]", &self.p(0usize))
            .field("p[1]", &self.p(1usize))
            .field("p[2]", &self.p(2usize))
            .field("p[3]", &self.p(3usize))
            .field("p[4]", &self.p(4usize))
            .field("p[5]", &self.p(5usize))
            .field("p[6]", &self.p(6usize))
            .field("p[7]", &self.p(7usize))
            .field("p[8]", &self.p(8usize))
            .field("p[9]", &self.p(9usize))
            .field("p[10]", &self.p(10usize))
            .field("p[11]", &self.p(11usize))
            .field("p[12]", &self.p(12usize))
            .field("p[13]", &self.p(13usize))
            .field("p[14]", &self.p(14usize))
            .field("p[15]", &self.p(15usize))
            .field("p[16]", &self.p(16usize))
            .field("p[17]", &self.p(17usize))
            .field("p[18]", &self.p(18usize))
            .field("p[19]", &self.p(19usize))
            .field("p[20]", &self.p(20usize))
            .field("p[21]", &self.p(21usize))
            .field("p[22]", &self.p(22usize))
            .field("p[23]", &self.p(23usize))
            .field("p[24]", &self.p(24usize))
            .field("p[25]", &self.p(25usize))
            .field("p[26]", &self.p(26usize))
            .field("p[27]", &self.p(27usize))
            .field("p[28]", &self.p(28usize))
            .field("p[29]", &self.p(29usize))
            .field("p[30]", &self.p(30usize))
            .field("p[31]", &self.p(31usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Dir {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Dir {{ p[0]: {=bool:?}, p[1]: {=bool:?}, p[2]: {=bool:?}, p[3]: {=bool:?}, p[4]: {=bool:?}, p[5]: {=bool:?}, p[6]: {=bool:?}, p[7]: {=bool:?}, p[8]: {=bool:?}, p[9]: {=bool:?}, p[10]: {=bool:?}, p[11]: {=bool:?}, p[12]: {=bool:?}, p[13]: {=bool:?}, p[14]: {=bool:?}, p[15]: {=bool:?}, p[16]: {=bool:?}, p[17]: {=bool:?}, p[18]: {=bool:?}, p[19]: {=bool:?}, p[20]: {=bool:?}, p[21]: {=bool:?}, p[22]: {=bool:?}, p[23]: {=bool:?}, p[24]: {=bool:?}, p[25]: {=bool:?}, p[26]: {=bool:?}, p[27]: {=bool:?}, p[28]: {=bool:?}, p[29]: {=bool:?}, p[30]: {=bool:?}, p[31]: {=bool:?} }}",
            self.p(0usize),
            self.p(1usize),
            self.p(2usize),
            self.p(3usize),
            self.p(4usize),
            self.p(5usize),
            self.p(6usize),
            self.p(7usize),
            self.p(8usize),
            self.p(9usize),
            self.p(10usize),
            self.p(11usize),
            self.p(12usize),
            self.p(13usize),
            self.p(14usize),
            self.p(15usize),
            self.p(16usize),
            self.p(17usize),
            self.p(18usize),
            self.p(19usize),
            self.p(20usize),
            self.p(21usize),
            self.p(22usize),
            self.p(23usize),
            self.p(24usize),
            self.p(25usize),
            self.p(26usize),
            self.p(27usize),
            self.p(28usize),
            self.p(29usize),
            self.p(30usize),
            self.p(31usize)
        )
    }
}
#[doc = "Pin Interrupt Falling Edge register"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fall(pub u32);
impl Fall {
    #[doc = "Falling edge detect. Bit n detects the falling edge of the pin selected in PINTSELn. Read 0: No falling edge has been detected on this pin since Reset or the last time a one was written to this bit. Write 0: no operation. Read 1: a falling edge has been detected since Reset or the last time a one was written to this bit. Write 1: clear falling edge detection for this pin."]
    #[must_use]
    #[inline(always)]
    pub const fn fdet(&self, n: usize) -> bool {
        assert!(n < 8usize);
        let offs = n;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Falling edge detect. Bit n detects the falling edge of the pin selected in PINTSELn. Read 0: No falling edge has been detected on this pin since Reset or the last time a one was written to this bit. Write 0: no operation. Read 1: a falling edge has been detected since Reset or the last time a one was written to this bit. Write 1: clear falling edge detection for this pin."]
    #[inline(always)]
    pub const fn set_fdet(&mut self, n: usize, val: bool) {
        assert!(n < 8usize);
        let offs = n;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Fall {
    #[inline(always)]
    fn default() -> Fall {
        Fall(0)
    }
}
impl core::fmt::Debug for Fall {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Fall")
            .field("fdet[0]", &self.fdet(0usize))
            .field("fdet[1]", &self.fdet(1usize))
            .field("fdet[2]", &self.fdet(2usize))
            .field("fdet[3]", &self.fdet(3usize))
            .field("fdet[4]", &self.fdet(4usize))
            .field("fdet[5]", &self.fdet(5usize))
            .field("fdet[6]", &self.fdet(6usize))
            .field("fdet[7]", &self.fdet(7usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Fall {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Fall {{ fdet[0]: {=bool:?}, fdet[1]: {=bool:?}, fdet[2]: {=bool:?}, fdet[3]: {=bool:?}, fdet[4]: {=bool:?}, fdet[5]: {=bool:?}, fdet[6]: {=bool:?}, fdet[7]: {=bool:?} }}",
            self.fdet(0usize),
            self.fdet(1usize),
            self.fdet(2usize),
            self.fdet(3usize),
            self.fdet(4usize),
            self.fdet(5usize),
            self.fdet(6usize),
            self.fdet(7usize)
        )
    }
}
#[doc = "Pin Interrupt Enable Falling Edge / Active Level register"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ienf(pub u32);
impl Ienf {
    #[doc = "Enables the falling edge or configures the active level interrupt for each pin interrupt. Bit n configures the pin interrupt selected in PINTSELn. 0 = Disable falling edge interrupt or set active interrupt level LOW. 1 = Enable falling edge interrupt enabled or set active interrupt level HIGH."]
    #[must_use]
    #[inline(always)]
    pub const fn enaf(&self, n: usize) -> bool {
        assert!(n < 8usize);
        let offs = n;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Enables the falling edge or configures the active level interrupt for each pin interrupt. Bit n configures the pin interrupt selected in PINTSELn. 0 = Disable falling edge interrupt or set active interrupt level LOW. 1 = Enable falling edge interrupt enabled or set active interrupt level HIGH."]
    #[inline(always)]
    pub const fn set_enaf(&mut self, n: usize, val: bool) {
        assert!(n < 8usize);
        let offs = n;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Ienf {
    #[inline(always)]
    fn default() -> Ienf {
        Ienf(0)
    }
}
impl core::fmt::Debug for Ienf {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ienf")
            .field("enaf[0]", &self.enaf(0usize))
            .field("enaf[1]", &self.enaf(1usize))
            .field("enaf[2]", &self.enaf(2usize))
            .field("enaf[3]", &self.enaf(3usize))
            .field("enaf[4]", &self.enaf(4usize))
            .field("enaf[5]", &self.enaf(5usize))
            .field("enaf[6]", &self.enaf(6usize))
            .field("enaf[7]", &self.enaf(7usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ienf {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ienf {{ enaf[0]: {=bool:?}, enaf[1]: {=bool:?}, enaf[2]: {=bool:?}, enaf[3]: {=bool:?}, enaf[4]: {=bool:?}, enaf[5]: {=bool:?}, enaf[6]: {=bool:?}, enaf[7]: {=bool:?} }}",
            self.enaf(0usize),
            self.enaf(1usize),
            self.enaf(2usize),
            self.enaf(3usize),
            self.enaf(4usize),
            self.enaf(5usize),
            self.enaf(6usize),
            self.enaf(7usize)
        )
    }
}
#[doc = "Pin Interrupt Enable (Rising) register"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ienr(pub u32);
impl Ienr {
    #[doc = "Enables the rising edge or level interrupt for each pin interrupt. Bit n configures the pin interrupt selected in PINTSELn. 0 = Disable rising edge or level interrupt. 1 = Enable rising edge or level interrupt."]
    #[must_use]
    #[inline(always)]
    pub const fn enrl(&self, n: usize) -> bool {
        assert!(n < 8usize);
        let offs = n;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Enables the rising edge or level interrupt for each pin interrupt. Bit n configures the pin interrupt selected in PINTSELn. 0 = Disable rising edge or level interrupt. 1 = Enable rising edge or level interrupt."]
    #[inline(always)]
    pub const fn set_enrl(&mut self, n: usize, val: bool) {
        assert!(n < 8usize);
        let offs = n;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Ienr {
    #[inline(always)]
    fn default() -> Ienr {
        Ienr(0)
    }
}
impl core::fmt::Debug for Ienr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ienr")
            .field("enrl[0]", &self.enrl(0usize))
            .field("enrl[1]", &self.enrl(1usize))
            .field("enrl[2]", &self.enrl(2usize))
            .field("enrl[3]", &self.enrl(3usize))
            .field("enrl[4]", &self.enrl(4usize))
            .field("enrl[5]", &self.enrl(5usize))
            .field("enrl[6]", &self.enrl(6usize))
            .field("enrl[7]", &self.enrl(7usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ienr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ienr {{ enrl[0]: {=bool:?}, enrl[1]: {=bool:?}, enrl[2]: {=bool:?}, enrl[3]: {=bool:?}, enrl[4]: {=bool:?}, enrl[5]: {=bool:?}, enrl[6]: {=bool:?}, enrl[7]: {=bool:?} }}",
            self.enrl(0usize),
            self.enrl(1usize),
            self.enrl(2usize),
            self.enrl(3usize),
            self.enrl(4usize),
            self.enrl(5usize),
            self.enrl(6usize),
            self.enrl(7usize)
        )
    }
}
#[doc = "Pin Interrupt Mode register"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Isel(pub u32);
impl Isel {
    #[doc = "Selects the interrupt mode for each pin interrupt. Bit n configures the pin interrupt selected in PINTSELn. 0 = Edge sensitive 1 = Level sensitive"]
    #[must_use]
    #[inline(always)]
    pub const fn pmode(&self, n: usize) -> bool {
        assert!(n < 8usize);
        let offs = n;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Selects the interrupt mode for each pin interrupt. Bit n configures the pin interrupt selected in PINTSELn. 0 = Edge sensitive 1 = Level sensitive"]
    #[inline(always)]
    pub const fn set_pmode(&mut self, n: usize, val: bool) {
        assert!(n < 8usize);
        let offs = n;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Isel {
    #[inline(always)]
    fn default() -> Isel {
        Isel(0)
    }
}
impl core::fmt::Debug for Isel {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Isel")
            .field("pmode[0]", &self.pmode(0usize))
            .field("pmode[1]", &self.pmode(1usize))
            .field("pmode[2]", &self.pmode(2usize))
            .field("pmode[3]", &self.pmode(3usize))
            .field("pmode[4]", &self.pmode(4usize))
            .field("pmode[5]", &self.pmode(5usize))
            .field("pmode[6]", &self.pmode(6usize))
            .field("pmode[7]", &self.pmode(7usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Isel {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Isel {{ pmode[0]: {=bool:?}, pmode[1]: {=bool:?}, pmode[2]: {=bool:?}, pmode[3]: {=bool:?}, pmode[4]: {=bool:?}, pmode[5]: {=bool:?}, pmode[6]: {=bool:?}, pmode[7]: {=bool:?} }}",
            self.pmode(0usize),
            self.pmode(1usize),
            self.pmode(2usize),
            self.pmode(3usize),
            self.pmode(4usize),
            self.pmode(5usize),
            self.pmode(6usize),
            self.pmode(7usize)
        )
    }
}
#[doc = "Pin Interrupt Status register"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ist(pub u32);
impl Ist {
    #[doc = "Pin interrupt status. Bit n returns the status, clears the edge interrupt, or inverts the active level of the pin selected in PINTSELn. Read 0: interrupt is not being requested for this interrupt pin. Write 0: no operation. Read 1: interrupt is being requested for this interrupt pin. Write 1 (edge-sensitive): clear rising- and falling-edge detection for this pin. Write 1 (level-sensitive): switch the active level for this pin (in the PINTENT_F register)."]
    #[must_use]
    #[inline(always)]
    pub const fn pstat(&self, n: usize) -> bool {
        assert!(n < 8usize);
        let offs = n;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Pin interrupt status. Bit n returns the status, clears the edge interrupt, or inverts the active level of the pin selected in PINTSELn. Read 0: interrupt is not being requested for this interrupt pin. Write 0: no operation. Read 1: interrupt is being requested for this interrupt pin. Write 1 (edge-sensitive): clear rising- and falling-edge detection for this pin. Write 1 (level-sensitive): switch the active level for this pin (in the PINTENT_F register)."]
    #[inline(always)]
    pub const fn set_pstat(&mut self, n: usize, val: bool) {
        assert!(n < 8usize);
        let offs = n;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Ist {
    #[inline(always)]
    fn default() -> Ist {
        Ist(0)
    }
}
impl core::fmt::Debug for Ist {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ist")
            .field("pstat[0]", &self.pstat(0usize))
            .field("pstat[1]", &self.pstat(1usize))
            .field("pstat[2]", &self.pstat(2usize))
            .field("pstat[3]", &self.pstat(3usize))
            .field("pstat[4]", &self.pstat(4usize))
            .field("pstat[5]", &self.pstat(5usize))
            .field("pstat[6]", &self.pstat(6usize))
            .field("pstat[7]", &self.pstat(7usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ist {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ist {{ pstat[0]: {=bool:?}, pstat[1]: {=bool:?}, pstat[2]: {=bool:?}, pstat[3]: {=bool:?}, pstat[4]: {=bool:?}, pstat[5]: {=bool:?}, pstat[6]: {=bool:?}, pstat[7]: {=bool:?} }}",
            self.pstat(0usize),
            self.pstat(1usize),
            self.pstat(2usize),
            self.pstat(3usize),
            self.pstat(4usize),
            self.pstat(5usize),
            self.pstat(6usize),
            self.pstat(7usize)
        )
    }
}
#[doc = "Mask register port 0/1"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mask(pub u32);
impl Mask {
    #[doc = "Controls which bits corresponding to P0/1_n are active in the P0/1 PIN register (bit 0 = P0/1_0, bit 1 = P0/1_1, ..., bit 31 = P0/1_31). 0 = Read MPORT: pin state; write MPORT: load output bit. 1 = Read MPORT: 0; write MPORT: output bit not affected."]
    #[must_use]
    #[inline(always)]
    pub const fn p(&self, n: usize) -> bool {
        assert!(n < 32usize);
        let offs = n;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Controls which bits corresponding to P0/1_n are active in the P0/1 PIN register (bit 0 = P0/1_0, bit 1 = P0/1_1, ..., bit 31 = P0/1_31). 0 = Read MPORT: pin state; write MPORT: load output bit. 1 = Read MPORT: 0; write MPORT: output bit not affected."]
    #[inline(always)]
    pub const fn set_p(&mut self, n: usize, val: bool) {
        assert!(n < 32usize);
        let offs = n;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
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
        f.debug_struct("Mask")
            .field("p[0]", &self.p(0usize))
            .field("p[1]", &self.p(1usize))
            .field("p[2]", &self.p(2usize))
            .field("p[3]", &self.p(3usize))
            .field("p[4]", &self.p(4usize))
            .field("p[5]", &self.p(5usize))
            .field("p[6]", &self.p(6usize))
            .field("p[7]", &self.p(7usize))
            .field("p[8]", &self.p(8usize))
            .field("p[9]", &self.p(9usize))
            .field("p[10]", &self.p(10usize))
            .field("p[11]", &self.p(11usize))
            .field("p[12]", &self.p(12usize))
            .field("p[13]", &self.p(13usize))
            .field("p[14]", &self.p(14usize))
            .field("p[15]", &self.p(15usize))
            .field("p[16]", &self.p(16usize))
            .field("p[17]", &self.p(17usize))
            .field("p[18]", &self.p(18usize))
            .field("p[19]", &self.p(19usize))
            .field("p[20]", &self.p(20usize))
            .field("p[21]", &self.p(21usize))
            .field("p[22]", &self.p(22usize))
            .field("p[23]", &self.p(23usize))
            .field("p[24]", &self.p(24usize))
            .field("p[25]", &self.p(25usize))
            .field("p[26]", &self.p(26usize))
            .field("p[27]", &self.p(27usize))
            .field("p[28]", &self.p(28usize))
            .field("p[29]", &self.p(29usize))
            .field("p[30]", &self.p(30usize))
            .field("p[31]", &self.p(31usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Mask {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Mask {{ p[0]: {=bool:?}, p[1]: {=bool:?}, p[2]: {=bool:?}, p[3]: {=bool:?}, p[4]: {=bool:?}, p[5]: {=bool:?}, p[6]: {=bool:?}, p[7]: {=bool:?}, p[8]: {=bool:?}, p[9]: {=bool:?}, p[10]: {=bool:?}, p[11]: {=bool:?}, p[12]: {=bool:?}, p[13]: {=bool:?}, p[14]: {=bool:?}, p[15]: {=bool:?}, p[16]: {=bool:?}, p[17]: {=bool:?}, p[18]: {=bool:?}, p[19]: {=bool:?}, p[20]: {=bool:?}, p[21]: {=bool:?}, p[22]: {=bool:?}, p[23]: {=bool:?}, p[24]: {=bool:?}, p[25]: {=bool:?}, p[26]: {=bool:?}, p[27]: {=bool:?}, p[28]: {=bool:?}, p[29]: {=bool:?}, p[30]: {=bool:?}, p[31]: {=bool:?} }}",
            self.p(0usize),
            self.p(1usize),
            self.p(2usize),
            self.p(3usize),
            self.p(4usize),
            self.p(5usize),
            self.p(6usize),
            self.p(7usize),
            self.p(8usize),
            self.p(9usize),
            self.p(10usize),
            self.p(11usize),
            self.p(12usize),
            self.p(13usize),
            self.p(14usize),
            self.p(15usize),
            self.p(16usize),
            self.p(17usize),
            self.p(18usize),
            self.p(19usize),
            self.p(20usize),
            self.p(21usize),
            self.p(22usize),
            self.p(23usize),
            self.p(24usize),
            self.p(25usize),
            self.p(26usize),
            self.p(27usize),
            self.p(28usize),
            self.p(29usize),
            self.p(30usize),
            self.p(31usize)
        )
    }
}
#[doc = "Masked port register port 0/1"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mpin(pub u32);
impl Mpin {
    #[doc = "Masked port register (bit 0 = P0/1_0, bit 1 = P0/1_1, ..., bit 31 = P0/1_31). 0 = Read: pin is LOW and/or the corresponding bit in the MASK register is 1; write: clear output bit if the corresponding bit in the MASK register is 0. 1 = Read: pin is HIGH and the corresponding bit in the MASK register is 0; write: set output bit if the corresponding bit in the MASK register is 0."]
    #[must_use]
    #[inline(always)]
    pub const fn p(&self, n: usize) -> bool {
        assert!(n < 32usize);
        let offs = n;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Masked port register (bit 0 = P0/1_0, bit 1 = P0/1_1, ..., bit 31 = P0/1_31). 0 = Read: pin is LOW and/or the corresponding bit in the MASK register is 1; write: clear output bit if the corresponding bit in the MASK register is 0. 1 = Read: pin is HIGH and the corresponding bit in the MASK register is 0; write: set output bit if the corresponding bit in the MASK register is 0."]
    #[inline(always)]
    pub const fn set_p(&mut self, n: usize, val: bool) {
        assert!(n < 32usize);
        let offs = n;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Mpin {
    #[inline(always)]
    fn default() -> Mpin {
        Mpin(0)
    }
}
impl core::fmt::Debug for Mpin {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Mpin")
            .field("p[0]", &self.p(0usize))
            .field("p[1]", &self.p(1usize))
            .field("p[2]", &self.p(2usize))
            .field("p[3]", &self.p(3usize))
            .field("p[4]", &self.p(4usize))
            .field("p[5]", &self.p(5usize))
            .field("p[6]", &self.p(6usize))
            .field("p[7]", &self.p(7usize))
            .field("p[8]", &self.p(8usize))
            .field("p[9]", &self.p(9usize))
            .field("p[10]", &self.p(10usize))
            .field("p[11]", &self.p(11usize))
            .field("p[12]", &self.p(12usize))
            .field("p[13]", &self.p(13usize))
            .field("p[14]", &self.p(14usize))
            .field("p[15]", &self.p(15usize))
            .field("p[16]", &self.p(16usize))
            .field("p[17]", &self.p(17usize))
            .field("p[18]", &self.p(18usize))
            .field("p[19]", &self.p(19usize))
            .field("p[20]", &self.p(20usize))
            .field("p[21]", &self.p(21usize))
            .field("p[22]", &self.p(22usize))
            .field("p[23]", &self.p(23usize))
            .field("p[24]", &self.p(24usize))
            .field("p[25]", &self.p(25usize))
            .field("p[26]", &self.p(26usize))
            .field("p[27]", &self.p(27usize))
            .field("p[28]", &self.p(28usize))
            .field("p[29]", &self.p(29usize))
            .field("p[30]", &self.p(30usize))
            .field("p[31]", &self.p(31usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Mpin {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Mpin {{ p[0]: {=bool:?}, p[1]: {=bool:?}, p[2]: {=bool:?}, p[3]: {=bool:?}, p[4]: {=bool:?}, p[5]: {=bool:?}, p[6]: {=bool:?}, p[7]: {=bool:?}, p[8]: {=bool:?}, p[9]: {=bool:?}, p[10]: {=bool:?}, p[11]: {=bool:?}, p[12]: {=bool:?}, p[13]: {=bool:?}, p[14]: {=bool:?}, p[15]: {=bool:?}, p[16]: {=bool:?}, p[17]: {=bool:?}, p[18]: {=bool:?}, p[19]: {=bool:?}, p[20]: {=bool:?}, p[21]: {=bool:?}, p[22]: {=bool:?}, p[23]: {=bool:?}, p[24]: {=bool:?}, p[25]: {=bool:?}, p[26]: {=bool:?}, p[27]: {=bool:?}, p[28]: {=bool:?}, p[29]: {=bool:?}, p[30]: {=bool:?}, p[31]: {=bool:?} }}",
            self.p(0usize),
            self.p(1usize),
            self.p(2usize),
            self.p(3usize),
            self.p(4usize),
            self.p(5usize),
            self.p(6usize),
            self.p(7usize),
            self.p(8usize),
            self.p(9usize),
            self.p(10usize),
            self.p(11usize),
            self.p(12usize),
            self.p(13usize),
            self.p(14usize),
            self.p(15usize),
            self.p(16usize),
            self.p(17usize),
            self.p(18usize),
            self.p(19usize),
            self.p(20usize),
            self.p(21usize),
            self.p(22usize),
            self.p(23usize),
            self.p(24usize),
            self.p(25usize),
            self.p(26usize),
            self.p(27usize),
            self.p(28usize),
            self.p(29usize),
            self.p(30usize),
            self.p(31usize)
        )
    }
}
#[doc = "Toggle port 0/1"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Not(pub u32);
impl Not {
    #[doc = "Toggle output bits: 0 = no operation. 1 = Toggle output bit."]
    #[must_use]
    #[inline(always)]
    pub const fn p(&self, n: usize) -> bool {
        assert!(n < 32usize);
        let offs = n;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Toggle output bits: 0 = no operation. 1 = Toggle output bit."]
    #[inline(always)]
    pub const fn set_p(&mut self, n: usize, val: bool) {
        assert!(n < 32usize);
        let offs = n;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Not {
    #[inline(always)]
    fn default() -> Not {
        Not(0)
    }
}
impl core::fmt::Debug for Not {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Not")
            .field("p[0]", &self.p(0usize))
            .field("p[1]", &self.p(1usize))
            .field("p[2]", &self.p(2usize))
            .field("p[3]", &self.p(3usize))
            .field("p[4]", &self.p(4usize))
            .field("p[5]", &self.p(5usize))
            .field("p[6]", &self.p(6usize))
            .field("p[7]", &self.p(7usize))
            .field("p[8]", &self.p(8usize))
            .field("p[9]", &self.p(9usize))
            .field("p[10]", &self.p(10usize))
            .field("p[11]", &self.p(11usize))
            .field("p[12]", &self.p(12usize))
            .field("p[13]", &self.p(13usize))
            .field("p[14]", &self.p(14usize))
            .field("p[15]", &self.p(15usize))
            .field("p[16]", &self.p(16usize))
            .field("p[17]", &self.p(17usize))
            .field("p[18]", &self.p(18usize))
            .field("p[19]", &self.p(19usize))
            .field("p[20]", &self.p(20usize))
            .field("p[21]", &self.p(21usize))
            .field("p[22]", &self.p(22usize))
            .field("p[23]", &self.p(23usize))
            .field("p[24]", &self.p(24usize))
            .field("p[25]", &self.p(25usize))
            .field("p[26]", &self.p(26usize))
            .field("p[27]", &self.p(27usize))
            .field("p[28]", &self.p(28usize))
            .field("p[29]", &self.p(29usize))
            .field("p[30]", &self.p(30usize))
            .field("p[31]", &self.p(31usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Not {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Not {{ p[0]: {=bool:?}, p[1]: {=bool:?}, p[2]: {=bool:?}, p[3]: {=bool:?}, p[4]: {=bool:?}, p[5]: {=bool:?}, p[6]: {=bool:?}, p[7]: {=bool:?}, p[8]: {=bool:?}, p[9]: {=bool:?}, p[10]: {=bool:?}, p[11]: {=bool:?}, p[12]: {=bool:?}, p[13]: {=bool:?}, p[14]: {=bool:?}, p[15]: {=bool:?}, p[16]: {=bool:?}, p[17]: {=bool:?}, p[18]: {=bool:?}, p[19]: {=bool:?}, p[20]: {=bool:?}, p[21]: {=bool:?}, p[22]: {=bool:?}, p[23]: {=bool:?}, p[24]: {=bool:?}, p[25]: {=bool:?}, p[26]: {=bool:?}, p[27]: {=bool:?}, p[28]: {=bool:?}, p[29]: {=bool:?}, p[30]: {=bool:?}, p[31]: {=bool:?} }}",
            self.p(0usize),
            self.p(1usize),
            self.p(2usize),
            self.p(3usize),
            self.p(4usize),
            self.p(5usize),
            self.p(6usize),
            self.p(7usize),
            self.p(8usize),
            self.p(9usize),
            self.p(10usize),
            self.p(11usize),
            self.p(12usize),
            self.p(13usize),
            self.p(14usize),
            self.p(15usize),
            self.p(16usize),
            self.p(17usize),
            self.p(18usize),
            self.p(19usize),
            self.p(20usize),
            self.p(21usize),
            self.p(22usize),
            self.p(23usize),
            self.p(24usize),
            self.p(25usize),
            self.p(26usize),
            self.p(27usize),
            self.p(28usize),
            self.p(29usize),
            self.p(30usize),
            self.p(31usize)
        )
    }
}
#[doc = "Portpin register port 0"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pin(pub u32);
impl Pin {
    #[doc = "Reads pin states or loads output bits (bit 0 = P0/1_0, bit 1 = P0/1_1, ..., bit 31 = P0/1_31). 0 = Read: pin is low; write: clear output bit. 1 = Read: pin is high; write: set output bit."]
    #[must_use]
    #[inline(always)]
    pub const fn p(&self, n: usize) -> bool {
        assert!(n < 32usize);
        let offs = n;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Reads pin states or loads output bits (bit 0 = P0/1_0, bit 1 = P0/1_1, ..., bit 31 = P0/1_31). 0 = Read: pin is low; write: clear output bit. 1 = Read: pin is high; write: set output bit."]
    #[inline(always)]
    pub const fn set_p(&mut self, n: usize, val: bool) {
        assert!(n < 32usize);
        let offs = n;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Pin {
    #[inline(always)]
    fn default() -> Pin {
        Pin(0)
    }
}
impl core::fmt::Debug for Pin {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pin")
            .field("p[0]", &self.p(0usize))
            .field("p[1]", &self.p(1usize))
            .field("p[2]", &self.p(2usize))
            .field("p[3]", &self.p(3usize))
            .field("p[4]", &self.p(4usize))
            .field("p[5]", &self.p(5usize))
            .field("p[6]", &self.p(6usize))
            .field("p[7]", &self.p(7usize))
            .field("p[8]", &self.p(8usize))
            .field("p[9]", &self.p(9usize))
            .field("p[10]", &self.p(10usize))
            .field("p[11]", &self.p(11usize))
            .field("p[12]", &self.p(12usize))
            .field("p[13]", &self.p(13usize))
            .field("p[14]", &self.p(14usize))
            .field("p[15]", &self.p(15usize))
            .field("p[16]", &self.p(16usize))
            .field("p[17]", &self.p(17usize))
            .field("p[18]", &self.p(18usize))
            .field("p[19]", &self.p(19usize))
            .field("p[20]", &self.p(20usize))
            .field("p[21]", &self.p(21usize))
            .field("p[22]", &self.p(22usize))
            .field("p[23]", &self.p(23usize))
            .field("p[24]", &self.p(24usize))
            .field("p[25]", &self.p(25usize))
            .field("p[26]", &self.p(26usize))
            .field("p[27]", &self.p(27usize))
            .field("p[28]", &self.p(28usize))
            .field("p[29]", &self.p(29usize))
            .field("p[30]", &self.p(30usize))
            .field("p[31]", &self.p(31usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pin {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pin {{ p[0]: {=bool:?}, p[1]: {=bool:?}, p[2]: {=bool:?}, p[3]: {=bool:?}, p[4]: {=bool:?}, p[5]: {=bool:?}, p[6]: {=bool:?}, p[7]: {=bool:?}, p[8]: {=bool:?}, p[9]: {=bool:?}, p[10]: {=bool:?}, p[11]: {=bool:?}, p[12]: {=bool:?}, p[13]: {=bool:?}, p[14]: {=bool:?}, p[15]: {=bool:?}, p[16]: {=bool:?}, p[17]: {=bool:?}, p[18]: {=bool:?}, p[19]: {=bool:?}, p[20]: {=bool:?}, p[21]: {=bool:?}, p[22]: {=bool:?}, p[23]: {=bool:?}, p[24]: {=bool:?}, p[25]: {=bool:?}, p[26]: {=bool:?}, p[27]: {=bool:?}, p[28]: {=bool:?}, p[29]: {=bool:?}, p[30]: {=bool:?}, p[31]: {=bool:?} }}",
            self.p(0usize),
            self.p(1usize),
            self.p(2usize),
            self.p(3usize),
            self.p(4usize),
            self.p(5usize),
            self.p(6usize),
            self.p(7usize),
            self.p(8usize),
            self.p(9usize),
            self.p(10usize),
            self.p(11usize),
            self.p(12usize),
            self.p(13usize),
            self.p(14usize),
            self.p(15usize),
            self.p(16usize),
            self.p(17usize),
            self.p(18usize),
            self.p(19usize),
            self.p(20usize),
            self.p(21usize),
            self.p(22usize),
            self.p(23usize),
            self.p(24usize),
            self.p(25usize),
            self.p(26usize),
            self.p(27usize),
            self.p(28usize),
            self.p(29usize),
            self.p(30usize),
            self.p(31usize)
        )
    }
}
#[doc = "GPIO grouped interrupt port 0/1 enable register"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PortEna(pub u32);
impl PortEna {
    #[doc = "Enable port 0/1 pin for group interrupt. Bit n corresponds to pin P0/1_n of port 0/1. 0 = the port 0/1 pin is disabled and does not contribute to the grouped interrupt. 1 = the port 0/1 pin is enabled and contributes to the grouped interrupt."]
    #[must_use]
    #[inline(always)]
    pub const fn ena(&self, n: usize) -> bool {
        assert!(n < 32usize);
        let offs = n;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Enable port 0/1 pin for group interrupt. Bit n corresponds to pin P0/1_n of port 0/1. 0 = the port 0/1 pin is disabled and does not contribute to the grouped interrupt. 1 = the port 0/1 pin is enabled and contributes to the grouped interrupt."]
    #[inline(always)]
    pub const fn set_ena(&mut self, n: usize, val: bool) {
        assert!(n < 32usize);
        let offs = n;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for PortEna {
    #[inline(always)]
    fn default() -> PortEna {
        PortEna(0)
    }
}
impl core::fmt::Debug for PortEna {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("PortEna")
            .field("ena[0]", &self.ena(0usize))
            .field("ena[1]", &self.ena(1usize))
            .field("ena[2]", &self.ena(2usize))
            .field("ena[3]", &self.ena(3usize))
            .field("ena[4]", &self.ena(4usize))
            .field("ena[5]", &self.ena(5usize))
            .field("ena[6]", &self.ena(6usize))
            .field("ena[7]", &self.ena(7usize))
            .field("ena[8]", &self.ena(8usize))
            .field("ena[9]", &self.ena(9usize))
            .field("ena[10]", &self.ena(10usize))
            .field("ena[11]", &self.ena(11usize))
            .field("ena[12]", &self.ena(12usize))
            .field("ena[13]", &self.ena(13usize))
            .field("ena[14]", &self.ena(14usize))
            .field("ena[15]", &self.ena(15usize))
            .field("ena[16]", &self.ena(16usize))
            .field("ena[17]", &self.ena(17usize))
            .field("ena[18]", &self.ena(18usize))
            .field("ena[19]", &self.ena(19usize))
            .field("ena[20]", &self.ena(20usize))
            .field("ena[21]", &self.ena(21usize))
            .field("ena[22]", &self.ena(22usize))
            .field("ena[23]", &self.ena(23usize))
            .field("ena[24]", &self.ena(24usize))
            .field("ena[25]", &self.ena(25usize))
            .field("ena[26]", &self.ena(26usize))
            .field("ena[27]", &self.ena(27usize))
            .field("ena[28]", &self.ena(28usize))
            .field("ena[29]", &self.ena(29usize))
            .field("ena[30]", &self.ena(30usize))
            .field("ena[31]", &self.ena(31usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for PortEna {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "PortEna {{ ena[0]: {=bool:?}, ena[1]: {=bool:?}, ena[2]: {=bool:?}, ena[3]: {=bool:?}, ena[4]: {=bool:?}, ena[5]: {=bool:?}, ena[6]: {=bool:?}, ena[7]: {=bool:?}, ena[8]: {=bool:?}, ena[9]: {=bool:?}, ena[10]: {=bool:?}, ena[11]: {=bool:?}, ena[12]: {=bool:?}, ena[13]: {=bool:?}, ena[14]: {=bool:?}, ena[15]: {=bool:?}, ena[16]: {=bool:?}, ena[17]: {=bool:?}, ena[18]: {=bool:?}, ena[19]: {=bool:?}, ena[20]: {=bool:?}, ena[21]: {=bool:?}, ena[22]: {=bool:?}, ena[23]: {=bool:?}, ena[24]: {=bool:?}, ena[25]: {=bool:?}, ena[26]: {=bool:?}, ena[27]: {=bool:?}, ena[28]: {=bool:?}, ena[29]: {=bool:?}, ena[30]: {=bool:?}, ena[31]: {=bool:?} }}",
            self.ena(0usize),
            self.ena(1usize),
            self.ena(2usize),
            self.ena(3usize),
            self.ena(4usize),
            self.ena(5usize),
            self.ena(6usize),
            self.ena(7usize),
            self.ena(8usize),
            self.ena(9usize),
            self.ena(10usize),
            self.ena(11usize),
            self.ena(12usize),
            self.ena(13usize),
            self.ena(14usize),
            self.ena(15usize),
            self.ena(16usize),
            self.ena(17usize),
            self.ena(18usize),
            self.ena(19usize),
            self.ena(20usize),
            self.ena(21usize),
            self.ena(22usize),
            self.ena(23usize),
            self.ena(24usize),
            self.ena(25usize),
            self.ena(26usize),
            self.ena(27usize),
            self.ena(28usize),
            self.ena(29usize),
            self.ena(30usize),
            self.ena(31usize)
        )
    }
}
#[doc = "GPIO grouped interrupt port 0 polarity register"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PortPol(pub u32);
impl PortPol {
    #[doc = "Configure pin polarity of port pins for group interrupt. Bit n corresponds to pin P0/1_n of port 0/1 . 0 = the pin is active LOW. If the level on this pin is LOW, the pin contributes to the group interrupt. 1 = the pin is active HIGH. If the level on this pin is HIGH, the pin contributes to the group interrupt."]
    #[must_use]
    #[inline(always)]
    pub const fn pol(&self, n: usize) -> bool {
        assert!(n < 32usize);
        let offs = n;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Configure pin polarity of port pins for group interrupt. Bit n corresponds to pin P0/1_n of port 0/1 . 0 = the pin is active LOW. If the level on this pin is LOW, the pin contributes to the group interrupt. 1 = the pin is active HIGH. If the level on this pin is HIGH, the pin contributes to the group interrupt."]
    #[inline(always)]
    pub const fn set_pol(&mut self, n: usize, val: bool) {
        assert!(n < 32usize);
        let offs = n;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for PortPol {
    #[inline(always)]
    fn default() -> PortPol {
        PortPol(0)
    }
}
impl core::fmt::Debug for PortPol {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("PortPol")
            .field("pol[0]", &self.pol(0usize))
            .field("pol[1]", &self.pol(1usize))
            .field("pol[2]", &self.pol(2usize))
            .field("pol[3]", &self.pol(3usize))
            .field("pol[4]", &self.pol(4usize))
            .field("pol[5]", &self.pol(5usize))
            .field("pol[6]", &self.pol(6usize))
            .field("pol[7]", &self.pol(7usize))
            .field("pol[8]", &self.pol(8usize))
            .field("pol[9]", &self.pol(9usize))
            .field("pol[10]", &self.pol(10usize))
            .field("pol[11]", &self.pol(11usize))
            .field("pol[12]", &self.pol(12usize))
            .field("pol[13]", &self.pol(13usize))
            .field("pol[14]", &self.pol(14usize))
            .field("pol[15]", &self.pol(15usize))
            .field("pol[16]", &self.pol(16usize))
            .field("pol[17]", &self.pol(17usize))
            .field("pol[18]", &self.pol(18usize))
            .field("pol[19]", &self.pol(19usize))
            .field("pol[20]", &self.pol(20usize))
            .field("pol[21]", &self.pol(21usize))
            .field("pol[22]", &self.pol(22usize))
            .field("pol[23]", &self.pol(23usize))
            .field("pol[24]", &self.pol(24usize))
            .field("pol[25]", &self.pol(25usize))
            .field("pol[26]", &self.pol(26usize))
            .field("pol[27]", &self.pol(27usize))
            .field("pol[28]", &self.pol(28usize))
            .field("pol[29]", &self.pol(29usize))
            .field("pol[30]", &self.pol(30usize))
            .field("pol[31]", &self.pol(31usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for PortPol {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "PortPol {{ pol[0]: {=bool:?}, pol[1]: {=bool:?}, pol[2]: {=bool:?}, pol[3]: {=bool:?}, pol[4]: {=bool:?}, pol[5]: {=bool:?}, pol[6]: {=bool:?}, pol[7]: {=bool:?}, pol[8]: {=bool:?}, pol[9]: {=bool:?}, pol[10]: {=bool:?}, pol[11]: {=bool:?}, pol[12]: {=bool:?}, pol[13]: {=bool:?}, pol[14]: {=bool:?}, pol[15]: {=bool:?}, pol[16]: {=bool:?}, pol[17]: {=bool:?}, pol[18]: {=bool:?}, pol[19]: {=bool:?}, pol[20]: {=bool:?}, pol[21]: {=bool:?}, pol[22]: {=bool:?}, pol[23]: {=bool:?}, pol[24]: {=bool:?}, pol[25]: {=bool:?}, pol[26]: {=bool:?}, pol[27]: {=bool:?}, pol[28]: {=bool:?}, pol[29]: {=bool:?}, pol[30]: {=bool:?}, pol[31]: {=bool:?} }}",
            self.pol(0usize),
            self.pol(1usize),
            self.pol(2usize),
            self.pol(3usize),
            self.pol(4usize),
            self.pol(5usize),
            self.pol(6usize),
            self.pol(7usize),
            self.pol(8usize),
            self.pol(9usize),
            self.pol(10usize),
            self.pol(11usize),
            self.pol(12usize),
            self.pol(13usize),
            self.pol(14usize),
            self.pol(15usize),
            self.pol(16usize),
            self.pol(17usize),
            self.pol(18usize),
            self.pol(19usize),
            self.pol(20usize),
            self.pol(21usize),
            self.pol(22usize),
            self.pol(23usize),
            self.pol(24usize),
            self.pol(25usize),
            self.pol(26usize),
            self.pol(27usize),
            self.pol(28usize),
            self.pol(29usize),
            self.pol(30usize),
            self.pol(31usize)
        )
    }
}
#[doc = "Pin Interrupt Rising Edge register"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rise(pub u32);
impl Rise {
    #[doc = "Rising edge detect. Bit n detects the rising edge of the pin selected in PINTSELn. Read 0: No rising edge has been detected on this pin since Reset or the last time a one was written to this bit. Write 0: no operation. Read 1: a rising edge has been detected since Reset or the last time a one was written to this bit. Write 1: clear rising edge detection for this pin."]
    #[must_use]
    #[inline(always)]
    pub const fn rdet(&self, n: usize) -> bool {
        assert!(n < 8usize);
        let offs = n;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Rising edge detect. Bit n detects the rising edge of the pin selected in PINTSELn. Read 0: No rising edge has been detected on this pin since Reset or the last time a one was written to this bit. Write 0: no operation. Read 1: a rising edge has been detected since Reset or the last time a one was written to this bit. Write 1: clear rising edge detection for this pin."]
    #[inline(always)]
    pub const fn set_rdet(&mut self, n: usize, val: bool) {
        assert!(n < 8usize);
        let offs = n;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Rise {
    #[inline(always)]
    fn default() -> Rise {
        Rise(0)
    }
}
impl core::fmt::Debug for Rise {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Rise")
            .field("rdet[0]", &self.rdet(0usize))
            .field("rdet[1]", &self.rdet(1usize))
            .field("rdet[2]", &self.rdet(2usize))
            .field("rdet[3]", &self.rdet(3usize))
            .field("rdet[4]", &self.rdet(4usize))
            .field("rdet[5]", &self.rdet(5usize))
            .field("rdet[6]", &self.rdet(6usize))
            .field("rdet[7]", &self.rdet(7usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Rise {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Rise {{ rdet[0]: {=bool:?}, rdet[1]: {=bool:?}, rdet[2]: {=bool:?}, rdet[3]: {=bool:?}, rdet[4]: {=bool:?}, rdet[5]: {=bool:?}, rdet[6]: {=bool:?}, rdet[7]: {=bool:?} }}",
            self.rdet(0usize),
            self.rdet(1usize),
            self.rdet(2usize),
            self.rdet(3usize),
            self.rdet(4usize),
            self.rdet(5usize),
            self.rdet(6usize),
            self.rdet(7usize)
        )
    }
}
#[doc = "Write: Set register for port 0/1 Read: output bits for port 0/1"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Set(pub u32);
impl Set {
    #[doc = "Read or set output bits. 0 = Read: output bit: write: no operation. 1 = Read: output bit; write: set output bit."]
    #[must_use]
    #[inline(always)]
    pub const fn p(&self, n: usize) -> bool {
        assert!(n < 32usize);
        let offs = n;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Read or set output bits. 0 = Read: output bit: write: no operation. 1 = Read: output bit; write: set output bit."]
    #[inline(always)]
    pub const fn set_p(&mut self, n: usize, val: bool) {
        assert!(n < 32usize);
        let offs = n;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Set {
    #[inline(always)]
    fn default() -> Set {
        Set(0)
    }
}
impl core::fmt::Debug for Set {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Set")
            .field("p[0]", &self.p(0usize))
            .field("p[1]", &self.p(1usize))
            .field("p[2]", &self.p(2usize))
            .field("p[3]", &self.p(3usize))
            .field("p[4]", &self.p(4usize))
            .field("p[5]", &self.p(5usize))
            .field("p[6]", &self.p(6usize))
            .field("p[7]", &self.p(7usize))
            .field("p[8]", &self.p(8usize))
            .field("p[9]", &self.p(9usize))
            .field("p[10]", &self.p(10usize))
            .field("p[11]", &self.p(11usize))
            .field("p[12]", &self.p(12usize))
            .field("p[13]", &self.p(13usize))
            .field("p[14]", &self.p(14usize))
            .field("p[15]", &self.p(15usize))
            .field("p[16]", &self.p(16usize))
            .field("p[17]", &self.p(17usize))
            .field("p[18]", &self.p(18usize))
            .field("p[19]", &self.p(19usize))
            .field("p[20]", &self.p(20usize))
            .field("p[21]", &self.p(21usize))
            .field("p[22]", &self.p(22usize))
            .field("p[23]", &self.p(23usize))
            .field("p[24]", &self.p(24usize))
            .field("p[25]", &self.p(25usize))
            .field("p[26]", &self.p(26usize))
            .field("p[27]", &self.p(27usize))
            .field("p[28]", &self.p(28usize))
            .field("p[29]", &self.p(29usize))
            .field("p[30]", &self.p(30usize))
            .field("p[31]", &self.p(31usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Set {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Set {{ p[0]: {=bool:?}, p[1]: {=bool:?}, p[2]: {=bool:?}, p[3]: {=bool:?}, p[4]: {=bool:?}, p[5]: {=bool:?}, p[6]: {=bool:?}, p[7]: {=bool:?}, p[8]: {=bool:?}, p[9]: {=bool:?}, p[10]: {=bool:?}, p[11]: {=bool:?}, p[12]: {=bool:?}, p[13]: {=bool:?}, p[14]: {=bool:?}, p[15]: {=bool:?}, p[16]: {=bool:?}, p[17]: {=bool:?}, p[18]: {=bool:?}, p[19]: {=bool:?}, p[20]: {=bool:?}, p[21]: {=bool:?}, p[22]: {=bool:?}, p[23]: {=bool:?}, p[24]: {=bool:?}, p[25]: {=bool:?}, p[26]: {=bool:?}, p[27]: {=bool:?}, p[28]: {=bool:?}, p[29]: {=bool:?}, p[30]: {=bool:?}, p[31]: {=bool:?} }}",
            self.p(0usize),
            self.p(1usize),
            self.p(2usize),
            self.p(3usize),
            self.p(4usize),
            self.p(5usize),
            self.p(6usize),
            self.p(7usize),
            self.p(8usize),
            self.p(9usize),
            self.p(10usize),
            self.p(11usize),
            self.p(12usize),
            self.p(13usize),
            self.p(14usize),
            self.p(15usize),
            self.p(16usize),
            self.p(17usize),
            self.p(18usize),
            self.p(19usize),
            self.p(20usize),
            self.p(21usize),
            self.p(22usize),
            self.p(23usize),
            self.p(24usize),
            self.p(25usize),
            self.p(26usize),
            self.p(27usize),
            self.p(28usize),
            self.p(29usize),
            self.p(30usize),
            self.p(31usize)
        )
    }
}
#[doc = "Set Pin Interrupt Enable Falling Edge / Active Level register"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sienf(pub u32);
impl Sienf {
    #[doc = "Ones written to this address set bits in the IENF, thus enabling interrupts. Bit n sets bit n in the IENF register. 0 = No operation. 1 = Select HIGH-active interrupt or enable falling edge interrupt."]
    #[must_use]
    #[inline(always)]
    pub const fn setenaf(&self, n: usize) -> bool {
        assert!(n < 8usize);
        let offs = n;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Ones written to this address set bits in the IENF, thus enabling interrupts. Bit n sets bit n in the IENF register. 0 = No operation. 1 = Select HIGH-active interrupt or enable falling edge interrupt."]
    #[inline(always)]
    pub const fn set_setenaf(&mut self, n: usize, val: bool) {
        assert!(n < 8usize);
        let offs = n;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Sienf {
    #[inline(always)]
    fn default() -> Sienf {
        Sienf(0)
    }
}
impl core::fmt::Debug for Sienf {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sienf")
            .field("setenaf[0]", &self.setenaf(0usize))
            .field("setenaf[1]", &self.setenaf(1usize))
            .field("setenaf[2]", &self.setenaf(2usize))
            .field("setenaf[3]", &self.setenaf(3usize))
            .field("setenaf[4]", &self.setenaf(4usize))
            .field("setenaf[5]", &self.setenaf(5usize))
            .field("setenaf[6]", &self.setenaf(6usize))
            .field("setenaf[7]", &self.setenaf(7usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sienf {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Sienf {{ setenaf[0]: {=bool:?}, setenaf[1]: {=bool:?}, setenaf[2]: {=bool:?}, setenaf[3]: {=bool:?}, setenaf[4]: {=bool:?}, setenaf[5]: {=bool:?}, setenaf[6]: {=bool:?}, setenaf[7]: {=bool:?} }}",
            self.setenaf(0usize),
            self.setenaf(1usize),
            self.setenaf(2usize),
            self.setenaf(3usize),
            self.setenaf(4usize),
            self.setenaf(5usize),
            self.setenaf(6usize),
            self.setenaf(7usize)
        )
    }
}
#[doc = "Set Pin Interrupt Enable (Rising) register"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sienr(pub u32);
impl Sienr {
    #[doc = "Ones written to this address set bits in the PINTEN_R, thus enabling interrupts. Bit n sets bit n in the PINTEN_R register. 0 = No operation. 1 = Enable rising edge or level interrupt."]
    #[must_use]
    #[inline(always)]
    pub const fn setenrl(&self, n: usize) -> bool {
        assert!(n < 8usize);
        let offs = n;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Ones written to this address set bits in the PINTEN_R, thus enabling interrupts. Bit n sets bit n in the PINTEN_R register. 0 = No operation. 1 = Enable rising edge or level interrupt."]
    #[inline(always)]
    pub const fn set_setenrl(&mut self, n: usize, val: bool) {
        assert!(n < 8usize);
        let offs = n;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Sienr {
    #[inline(always)]
    fn default() -> Sienr {
        Sienr(0)
    }
}
impl core::fmt::Debug for Sienr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sienr")
            .field("setenrl[0]", &self.setenrl(0usize))
            .field("setenrl[1]", &self.setenrl(1usize))
            .field("setenrl[2]", &self.setenrl(2usize))
            .field("setenrl[3]", &self.setenrl(3usize))
            .field("setenrl[4]", &self.setenrl(4usize))
            .field("setenrl[5]", &self.setenrl(5usize))
            .field("setenrl[6]", &self.setenrl(6usize))
            .field("setenrl[7]", &self.setenrl(7usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sienr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Sienr {{ setenrl[0]: {=bool:?}, setenrl[1]: {=bool:?}, setenrl[2]: {=bool:?}, setenrl[3]: {=bool:?}, setenrl[4]: {=bool:?}, setenrl[5]: {=bool:?}, setenrl[6]: {=bool:?}, setenrl[7]: {=bool:?} }}",
            self.setenrl(0usize),
            self.setenrl(1usize),
            self.setenrl(2usize),
            self.setenrl(3usize),
            self.setenrl(4usize),
            self.setenrl(5usize),
            self.setenrl(6usize),
            self.setenrl(7usize)
        )
    }
}

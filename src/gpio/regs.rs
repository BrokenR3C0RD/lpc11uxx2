#[doc = "Byte pin registers"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct B {
    ptr: *mut u8,
}
unsafe impl Send for B {}
unsafe impl Sync for B {}
impl B {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Byte pin registers port %s; pins PIO%s_0 to PIO%s_31"]
    #[inline(always)]
    pub const fn p(self, n: usize) -> crate::common::Reg<P, crate::common::RW> {
        assert!(n < 32usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x0usize + n * 1usize) as _) }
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
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Ones written to this address clears bits in the IENF, thus disabling interrupts. Bit n clears bit n in the IENF register. 0 = No operation. 1 = LOW-active interrupt selected or falling edge interrupt disabled."]
    #[inline(always)]
    pub const fn set_cenaf(&mut self, n: usize, val: bool) {
        assert!(n < 8usize);
        let offs = 0usize + n * 1usize;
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
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Ones written to this address clear bits in the IENR, thus disabling the interrupts. Bit n clears bit n in the IENR register. 0 = No operation. 1 = Disable rising edge or level interrupt."]
    #[inline(always)]
    pub const fn set_cenrl(&mut self, n: usize, val: bool) {
        assert!(n < 8usize);
        let offs = 0usize + n * 1usize;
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
    pub const fn clr(&self, n: usize) -> bool {
        assert!(n < 32usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Clear output bits: 0 = No operation. 1 = Clear output bit."]
    #[inline(always)]
    pub const fn set_clr(&mut self, n: usize, val: bool) {
        assert!(n < 32usize);
        let offs = 0usize + n * 1usize;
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
            .field("clr[0]", &self.clr(0usize))
            .field("clr[1]", &self.clr(1usize))
            .field("clr[2]", &self.clr(2usize))
            .field("clr[3]", &self.clr(3usize))
            .field("clr[4]", &self.clr(4usize))
            .field("clr[5]", &self.clr(5usize))
            .field("clr[6]", &self.clr(6usize))
            .field("clr[7]", &self.clr(7usize))
            .field("clr[8]", &self.clr(8usize))
            .field("clr[9]", &self.clr(9usize))
            .field("clr[10]", &self.clr(10usize))
            .field("clr[11]", &self.clr(11usize))
            .field("clr[12]", &self.clr(12usize))
            .field("clr[13]", &self.clr(13usize))
            .field("clr[14]", &self.clr(14usize))
            .field("clr[15]", &self.clr(15usize))
            .field("clr[16]", &self.clr(16usize))
            .field("clr[17]", &self.clr(17usize))
            .field("clr[18]", &self.clr(18usize))
            .field("clr[19]", &self.clr(19usize))
            .field("clr[20]", &self.clr(20usize))
            .field("clr[21]", &self.clr(21usize))
            .field("clr[22]", &self.clr(22usize))
            .field("clr[23]", &self.clr(23usize))
            .field("clr[24]", &self.clr(24usize))
            .field("clr[25]", &self.clr(25usize))
            .field("clr[26]", &self.clr(26usize))
            .field("clr[27]", &self.clr(27usize))
            .field("clr[28]", &self.clr(28usize))
            .field("clr[29]", &self.clr(29usize))
            .field("clr[30]", &self.clr(30usize))
            .field("clr[31]", &self.clr(31usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Clr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Clr {{ clr[0]: {=bool:?}, clr[1]: {=bool:?}, clr[2]: {=bool:?}, clr[3]: {=bool:?}, clr[4]: {=bool:?}, clr[5]: {=bool:?}, clr[6]: {=bool:?}, clr[7]: {=bool:?}, clr[8]: {=bool:?}, clr[9]: {=bool:?}, clr[10]: {=bool:?}, clr[11]: {=bool:?}, clr[12]: {=bool:?}, clr[13]: {=bool:?}, clr[14]: {=bool:?}, clr[15]: {=bool:?}, clr[16]: {=bool:?}, clr[17]: {=bool:?}, clr[18]: {=bool:?}, clr[19]: {=bool:?}, clr[20]: {=bool:?}, clr[21]: {=bool:?}, clr[22]: {=bool:?}, clr[23]: {=bool:?}, clr[24]: {=bool:?}, clr[25]: {=bool:?}, clr[26]: {=bool:?}, clr[27]: {=bool:?}, clr[28]: {=bool:?}, clr[29]: {=bool:?}, clr[30]: {=bool:?}, clr[31]: {=bool:?} }}",
            self.clr(0usize),
            self.clr(1usize),
            self.clr(2usize),
            self.clr(3usize),
            self.clr(4usize),
            self.clr(5usize),
            self.clr(6usize),
            self.clr(7usize),
            self.clr(8usize),
            self.clr(9usize),
            self.clr(10usize),
            self.clr(11usize),
            self.clr(12usize),
            self.clr(13usize),
            self.clr(14usize),
            self.clr(15usize),
            self.clr(16usize),
            self.clr(17usize),
            self.clr(18usize),
            self.clr(19usize),
            self.clr(20usize),
            self.clr(21usize),
            self.clr(22usize),
            self.clr(23usize),
            self.clr(24usize),
            self.clr(25usize),
            self.clr(26usize),
            self.clr(27usize),
            self.clr(28usize),
            self.clr(29usize),
            self.clr(30usize),
            self.clr(31usize)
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
        let val = (self.0 >> 0usize) & 0x01;
        super::vals::Int::from_bits(val as u8)
    }
    #[doc = "Group interrupt status. This bit is cleared by writing a one to it. Writing zero has no effect."]
    #[inline(always)]
    pub const fn set_int(&mut self, val: super::vals::Int) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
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
    pub const fn dir(&self, n: usize) -> bool {
        assert!(n < 32usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Selects pin direction for pin P0/1_n (bit 0 = P0/1_0, bit 1 = P0_1, ..., bit 31 = P0/1_31). 0 = input. 1 = output."]
    #[inline(always)]
    pub const fn set_dir(&mut self, n: usize, val: bool) {
        assert!(n < 32usize);
        let offs = 0usize + n * 1usize;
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
            .field("dir[0]", &self.dir(0usize))
            .field("dir[1]", &self.dir(1usize))
            .field("dir[2]", &self.dir(2usize))
            .field("dir[3]", &self.dir(3usize))
            .field("dir[4]", &self.dir(4usize))
            .field("dir[5]", &self.dir(5usize))
            .field("dir[6]", &self.dir(6usize))
            .field("dir[7]", &self.dir(7usize))
            .field("dir[8]", &self.dir(8usize))
            .field("dir[9]", &self.dir(9usize))
            .field("dir[10]", &self.dir(10usize))
            .field("dir[11]", &self.dir(11usize))
            .field("dir[12]", &self.dir(12usize))
            .field("dir[13]", &self.dir(13usize))
            .field("dir[14]", &self.dir(14usize))
            .field("dir[15]", &self.dir(15usize))
            .field("dir[16]", &self.dir(16usize))
            .field("dir[17]", &self.dir(17usize))
            .field("dir[18]", &self.dir(18usize))
            .field("dir[19]", &self.dir(19usize))
            .field("dir[20]", &self.dir(20usize))
            .field("dir[21]", &self.dir(21usize))
            .field("dir[22]", &self.dir(22usize))
            .field("dir[23]", &self.dir(23usize))
            .field("dir[24]", &self.dir(24usize))
            .field("dir[25]", &self.dir(25usize))
            .field("dir[26]", &self.dir(26usize))
            .field("dir[27]", &self.dir(27usize))
            .field("dir[28]", &self.dir(28usize))
            .field("dir[29]", &self.dir(29usize))
            .field("dir[30]", &self.dir(30usize))
            .field("dir[31]", &self.dir(31usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Dir {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Dir {{ dir[0]: {=bool:?}, dir[1]: {=bool:?}, dir[2]: {=bool:?}, dir[3]: {=bool:?}, dir[4]: {=bool:?}, dir[5]: {=bool:?}, dir[6]: {=bool:?}, dir[7]: {=bool:?}, dir[8]: {=bool:?}, dir[9]: {=bool:?}, dir[10]: {=bool:?}, dir[11]: {=bool:?}, dir[12]: {=bool:?}, dir[13]: {=bool:?}, dir[14]: {=bool:?}, dir[15]: {=bool:?}, dir[16]: {=bool:?}, dir[17]: {=bool:?}, dir[18]: {=bool:?}, dir[19]: {=bool:?}, dir[20]: {=bool:?}, dir[21]: {=bool:?}, dir[22]: {=bool:?}, dir[23]: {=bool:?}, dir[24]: {=bool:?}, dir[25]: {=bool:?}, dir[26]: {=bool:?}, dir[27]: {=bool:?}, dir[28]: {=bool:?}, dir[29]: {=bool:?}, dir[30]: {=bool:?}, dir[31]: {=bool:?} }}",
            self.dir(0usize),
            self.dir(1usize),
            self.dir(2usize),
            self.dir(3usize),
            self.dir(4usize),
            self.dir(5usize),
            self.dir(6usize),
            self.dir(7usize),
            self.dir(8usize),
            self.dir(9usize),
            self.dir(10usize),
            self.dir(11usize),
            self.dir(12usize),
            self.dir(13usize),
            self.dir(14usize),
            self.dir(15usize),
            self.dir(16usize),
            self.dir(17usize),
            self.dir(18usize),
            self.dir(19usize),
            self.dir(20usize),
            self.dir(21usize),
            self.dir(22usize),
            self.dir(23usize),
            self.dir(24usize),
            self.dir(25usize),
            self.dir(26usize),
            self.dir(27usize),
            self.dir(28usize),
            self.dir(29usize),
            self.dir(30usize),
            self.dir(31usize)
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
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Falling edge detect. Bit n detects the falling edge of the pin selected in PINTSELn. Read 0: No falling edge has been detected on this pin since Reset or the last time a one was written to this bit. Write 0: no operation. Read 1: a falling edge has been detected since Reset or the last time a one was written to this bit. Write 1: clear falling edge detection for this pin."]
    #[inline(always)]
    pub const fn set_fdet(&mut self, n: usize, val: bool) {
        assert!(n < 8usize);
        let offs = 0usize + n * 1usize;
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
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Enables the falling edge or configures the active level interrupt for each pin interrupt. Bit n configures the pin interrupt selected in PINTSELn. 0 = Disable falling edge interrupt or set active interrupt level LOW. 1 = Enable falling edge interrupt enabled or set active interrupt level HIGH."]
    #[inline(always)]
    pub const fn set_enaf(&mut self, n: usize, val: bool) {
        assert!(n < 8usize);
        let offs = 0usize + n * 1usize;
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
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Enables the rising edge or level interrupt for each pin interrupt. Bit n configures the pin interrupt selected in PINTSELn. 0 = Disable rising edge or level interrupt. 1 = Enable rising edge or level interrupt."]
    #[inline(always)]
    pub const fn set_enrl(&mut self, n: usize, val: bool) {
        assert!(n < 8usize);
        let offs = 0usize + n * 1usize;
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
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Selects the interrupt mode for each pin interrupt. Bit n configures the pin interrupt selected in PINTSELn. 0 = Edge sensitive 1 = Level sensitive"]
    #[inline(always)]
    pub const fn set_pmode(&mut self, n: usize, val: bool) {
        assert!(n < 8usize);
        let offs = 0usize + n * 1usize;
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
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Pin interrupt status. Bit n returns the status, clears the edge interrupt, or inverts the active level of the pin selected in PINTSELn. Read 0: interrupt is not being requested for this interrupt pin. Write 0: no operation. Read 1: interrupt is being requested for this interrupt pin. Write 1 (edge-sensitive): clear rising- and falling-edge detection for this pin. Write 1 (level-sensitive): switch the active level for this pin (in the PINTENT_F register)."]
    #[inline(always)]
    pub const fn set_pstat(&mut self, n: usize, val: bool) {
        assert!(n < 8usize);
        let offs = 0usize + n * 1usize;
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
    pub const fn mask(&self, n: usize) -> bool {
        assert!(n < 32usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Controls which bits corresponding to P0/1_n are active in the P0/1 PIN register (bit 0 = P0/1_0, bit 1 = P0/1_1, ..., bit 31 = P0/1_31). 0 = Read MPORT: pin state; write MPORT: load output bit. 1 = Read MPORT: 0; write MPORT: output bit not affected."]
    #[inline(always)]
    pub const fn set_mask(&mut self, n: usize, val: bool) {
        assert!(n < 32usize);
        let offs = 0usize + n * 1usize;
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
            .field("mask[0]", &self.mask(0usize))
            .field("mask[1]", &self.mask(1usize))
            .field("mask[2]", &self.mask(2usize))
            .field("mask[3]", &self.mask(3usize))
            .field("mask[4]", &self.mask(4usize))
            .field("mask[5]", &self.mask(5usize))
            .field("mask[6]", &self.mask(6usize))
            .field("mask[7]", &self.mask(7usize))
            .field("mask[8]", &self.mask(8usize))
            .field("mask[9]", &self.mask(9usize))
            .field("mask[10]", &self.mask(10usize))
            .field("mask[11]", &self.mask(11usize))
            .field("mask[12]", &self.mask(12usize))
            .field("mask[13]", &self.mask(13usize))
            .field("mask[14]", &self.mask(14usize))
            .field("mask[15]", &self.mask(15usize))
            .field("mask[16]", &self.mask(16usize))
            .field("mask[17]", &self.mask(17usize))
            .field("mask[18]", &self.mask(18usize))
            .field("mask[19]", &self.mask(19usize))
            .field("mask[20]", &self.mask(20usize))
            .field("mask[21]", &self.mask(21usize))
            .field("mask[22]", &self.mask(22usize))
            .field("mask[23]", &self.mask(23usize))
            .field("mask[24]", &self.mask(24usize))
            .field("mask[25]", &self.mask(25usize))
            .field("mask[26]", &self.mask(26usize))
            .field("mask[27]", &self.mask(27usize))
            .field("mask[28]", &self.mask(28usize))
            .field("mask[29]", &self.mask(29usize))
            .field("mask[30]", &self.mask(30usize))
            .field("mask[31]", &self.mask(31usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Mask {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Mask {{ mask[0]: {=bool:?}, mask[1]: {=bool:?}, mask[2]: {=bool:?}, mask[3]: {=bool:?}, mask[4]: {=bool:?}, mask[5]: {=bool:?}, mask[6]: {=bool:?}, mask[7]: {=bool:?}, mask[8]: {=bool:?}, mask[9]: {=bool:?}, mask[10]: {=bool:?}, mask[11]: {=bool:?}, mask[12]: {=bool:?}, mask[13]: {=bool:?}, mask[14]: {=bool:?}, mask[15]: {=bool:?}, mask[16]: {=bool:?}, mask[17]: {=bool:?}, mask[18]: {=bool:?}, mask[19]: {=bool:?}, mask[20]: {=bool:?}, mask[21]: {=bool:?}, mask[22]: {=bool:?}, mask[23]: {=bool:?}, mask[24]: {=bool:?}, mask[25]: {=bool:?}, mask[26]: {=bool:?}, mask[27]: {=bool:?}, mask[28]: {=bool:?}, mask[29]: {=bool:?}, mask[30]: {=bool:?}, mask[31]: {=bool:?} }}",
            self.mask(0usize),
            self.mask(1usize),
            self.mask(2usize),
            self.mask(3usize),
            self.mask(4usize),
            self.mask(5usize),
            self.mask(6usize),
            self.mask(7usize),
            self.mask(8usize),
            self.mask(9usize),
            self.mask(10usize),
            self.mask(11usize),
            self.mask(12usize),
            self.mask(13usize),
            self.mask(14usize),
            self.mask(15usize),
            self.mask(16usize),
            self.mask(17usize),
            self.mask(18usize),
            self.mask(19usize),
            self.mask(20usize),
            self.mask(21usize),
            self.mask(22usize),
            self.mask(23usize),
            self.mask(24usize),
            self.mask(25usize),
            self.mask(26usize),
            self.mask(27usize),
            self.mask(28usize),
            self.mask(29usize),
            self.mask(30usize),
            self.mask(31usize)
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
    pub const fn mport(&self, n: usize) -> bool {
        assert!(n < 32usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Masked port register (bit 0 = P0/1_0, bit 1 = P0/1_1, ..., bit 31 = P0/1_31). 0 = Read: pin is LOW and/or the corresponding bit in the MASK register is 1; write: clear output bit if the corresponding bit in the MASK register is 0. 1 = Read: pin is HIGH and the corresponding bit in the MASK register is 0; write: set output bit if the corresponding bit in the MASK register is 0."]
    #[inline(always)]
    pub const fn set_mport(&mut self, n: usize, val: bool) {
        assert!(n < 32usize);
        let offs = 0usize + n * 1usize;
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
            .field("mport[0]", &self.mport(0usize))
            .field("mport[1]", &self.mport(1usize))
            .field("mport[2]", &self.mport(2usize))
            .field("mport[3]", &self.mport(3usize))
            .field("mport[4]", &self.mport(4usize))
            .field("mport[5]", &self.mport(5usize))
            .field("mport[6]", &self.mport(6usize))
            .field("mport[7]", &self.mport(7usize))
            .field("mport[8]", &self.mport(8usize))
            .field("mport[9]", &self.mport(9usize))
            .field("mport[10]", &self.mport(10usize))
            .field("mport[11]", &self.mport(11usize))
            .field("mport[12]", &self.mport(12usize))
            .field("mport[13]", &self.mport(13usize))
            .field("mport[14]", &self.mport(14usize))
            .field("mport[15]", &self.mport(15usize))
            .field("mport[16]", &self.mport(16usize))
            .field("mport[17]", &self.mport(17usize))
            .field("mport[18]", &self.mport(18usize))
            .field("mport[19]", &self.mport(19usize))
            .field("mport[20]", &self.mport(20usize))
            .field("mport[21]", &self.mport(21usize))
            .field("mport[22]", &self.mport(22usize))
            .field("mport[23]", &self.mport(23usize))
            .field("mport[24]", &self.mport(24usize))
            .field("mport[25]", &self.mport(25usize))
            .field("mport[26]", &self.mport(26usize))
            .field("mport[27]", &self.mport(27usize))
            .field("mport[28]", &self.mport(28usize))
            .field("mport[29]", &self.mport(29usize))
            .field("mport[30]", &self.mport(30usize))
            .field("mport[31]", &self.mport(31usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Mpin {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Mpin {{ mport[0]: {=bool:?}, mport[1]: {=bool:?}, mport[2]: {=bool:?}, mport[3]: {=bool:?}, mport[4]: {=bool:?}, mport[5]: {=bool:?}, mport[6]: {=bool:?}, mport[7]: {=bool:?}, mport[8]: {=bool:?}, mport[9]: {=bool:?}, mport[10]: {=bool:?}, mport[11]: {=bool:?}, mport[12]: {=bool:?}, mport[13]: {=bool:?}, mport[14]: {=bool:?}, mport[15]: {=bool:?}, mport[16]: {=bool:?}, mport[17]: {=bool:?}, mport[18]: {=bool:?}, mport[19]: {=bool:?}, mport[20]: {=bool:?}, mport[21]: {=bool:?}, mport[22]: {=bool:?}, mport[23]: {=bool:?}, mport[24]: {=bool:?}, mport[25]: {=bool:?}, mport[26]: {=bool:?}, mport[27]: {=bool:?}, mport[28]: {=bool:?}, mport[29]: {=bool:?}, mport[30]: {=bool:?}, mport[31]: {=bool:?} }}",
            self.mport(0usize),
            self.mport(1usize),
            self.mport(2usize),
            self.mport(3usize),
            self.mport(4usize),
            self.mport(5usize),
            self.mport(6usize),
            self.mport(7usize),
            self.mport(8usize),
            self.mport(9usize),
            self.mport(10usize),
            self.mport(11usize),
            self.mport(12usize),
            self.mport(13usize),
            self.mport(14usize),
            self.mport(15usize),
            self.mport(16usize),
            self.mport(17usize),
            self.mport(18usize),
            self.mport(19usize),
            self.mport(20usize),
            self.mport(21usize),
            self.mport(22usize),
            self.mport(23usize),
            self.mport(24usize),
            self.mport(25usize),
            self.mport(26usize),
            self.mport(27usize),
            self.mport(28usize),
            self.mport(29usize),
            self.mport(30usize),
            self.mport(31usize)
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
    pub const fn not(&self, n: usize) -> bool {
        assert!(n < 32usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Toggle output bits: 0 = no operation. 1 = Toggle output bit."]
    #[inline(always)]
    pub const fn set_not(&mut self, n: usize, val: bool) {
        assert!(n < 32usize);
        let offs = 0usize + n * 1usize;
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
            .field("not[0]", &self.not(0usize))
            .field("not[1]", &self.not(1usize))
            .field("not[2]", &self.not(2usize))
            .field("not[3]", &self.not(3usize))
            .field("not[4]", &self.not(4usize))
            .field("not[5]", &self.not(5usize))
            .field("not[6]", &self.not(6usize))
            .field("not[7]", &self.not(7usize))
            .field("not[8]", &self.not(8usize))
            .field("not[9]", &self.not(9usize))
            .field("not[10]", &self.not(10usize))
            .field("not[11]", &self.not(11usize))
            .field("not[12]", &self.not(12usize))
            .field("not[13]", &self.not(13usize))
            .field("not[14]", &self.not(14usize))
            .field("not[15]", &self.not(15usize))
            .field("not[16]", &self.not(16usize))
            .field("not[17]", &self.not(17usize))
            .field("not[18]", &self.not(18usize))
            .field("not[19]", &self.not(19usize))
            .field("not[20]", &self.not(20usize))
            .field("not[21]", &self.not(21usize))
            .field("not[22]", &self.not(22usize))
            .field("not[23]", &self.not(23usize))
            .field("not[24]", &self.not(24usize))
            .field("not[25]", &self.not(25usize))
            .field("not[26]", &self.not(26usize))
            .field("not[27]", &self.not(27usize))
            .field("not[28]", &self.not(28usize))
            .field("not[29]", &self.not(29usize))
            .field("not[30]", &self.not(30usize))
            .field("not[31]", &self.not(31usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Not {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Not {{ not[0]: {=bool:?}, not[1]: {=bool:?}, not[2]: {=bool:?}, not[3]: {=bool:?}, not[4]: {=bool:?}, not[5]: {=bool:?}, not[6]: {=bool:?}, not[7]: {=bool:?}, not[8]: {=bool:?}, not[9]: {=bool:?}, not[10]: {=bool:?}, not[11]: {=bool:?}, not[12]: {=bool:?}, not[13]: {=bool:?}, not[14]: {=bool:?}, not[15]: {=bool:?}, not[16]: {=bool:?}, not[17]: {=bool:?}, not[18]: {=bool:?}, not[19]: {=bool:?}, not[20]: {=bool:?}, not[21]: {=bool:?}, not[22]: {=bool:?}, not[23]: {=bool:?}, not[24]: {=bool:?}, not[25]: {=bool:?}, not[26]: {=bool:?}, not[27]: {=bool:?}, not[28]: {=bool:?}, not[29]: {=bool:?}, not[30]: {=bool:?}, not[31]: {=bool:?} }}",
            self.not(0usize),
            self.not(1usize),
            self.not(2usize),
            self.not(3usize),
            self.not(4usize),
            self.not(5usize),
            self.not(6usize),
            self.not(7usize),
            self.not(8usize),
            self.not(9usize),
            self.not(10usize),
            self.not(11usize),
            self.not(12usize),
            self.not(13usize),
            self.not(14usize),
            self.not(15usize),
            self.not(16usize),
            self.not(17usize),
            self.not(18usize),
            self.not(19usize),
            self.not(20usize),
            self.not(21usize),
            self.not(22usize),
            self.not(23usize),
            self.not(24usize),
            self.not(25usize),
            self.not(26usize),
            self.not(27usize),
            self.not(28usize),
            self.not(29usize),
            self.not(30usize),
            self.not(31usize)
        )
    }
}
#[doc = "Byte pin registers port %s; pins PIO%s_0 to PIO%s_31"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct P(pub u8);
impl P {
    #[doc = "Read: state of the pin P0_n, regardless of direction, masking, or alternate function, except that pins configured as analog I/O always read as 0. Write: loads the pin's output bit."]
    #[must_use]
    #[inline(always)]
    pub const fn pbyte(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Read: state of the pin P0_n, regardless of direction, masking, or alternate function, except that pins configured as analog I/O always read as 0. Write: loads the pin's output bit."]
    #[inline(always)]
    pub const fn set_pbyte(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01) << 0usize);
    }
}
impl Default for P {
    #[inline(always)]
    fn default() -> P {
        P(0)
    }
}
impl core::fmt::Debug for P {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("P").field("pbyte", &self.pbyte()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for P {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "P {{ pbyte: {=bool:?} }}", self.pbyte())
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
    pub const fn port(&self, n: usize) -> bool {
        assert!(n < 32usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Reads pin states or loads output bits (bit 0 = P0/1_0, bit 1 = P0/1_1, ..., bit 31 = P0/1_31). 0 = Read: pin is low; write: clear output bit. 1 = Read: pin is high; write: set output bit."]
    #[inline(always)]
    pub const fn set_port(&mut self, n: usize, val: bool) {
        assert!(n < 32usize);
        let offs = 0usize + n * 1usize;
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
            .field("port[0]", &self.port(0usize))
            .field("port[1]", &self.port(1usize))
            .field("port[2]", &self.port(2usize))
            .field("port[3]", &self.port(3usize))
            .field("port[4]", &self.port(4usize))
            .field("port[5]", &self.port(5usize))
            .field("port[6]", &self.port(6usize))
            .field("port[7]", &self.port(7usize))
            .field("port[8]", &self.port(8usize))
            .field("port[9]", &self.port(9usize))
            .field("port[10]", &self.port(10usize))
            .field("port[11]", &self.port(11usize))
            .field("port[12]", &self.port(12usize))
            .field("port[13]", &self.port(13usize))
            .field("port[14]", &self.port(14usize))
            .field("port[15]", &self.port(15usize))
            .field("port[16]", &self.port(16usize))
            .field("port[17]", &self.port(17usize))
            .field("port[18]", &self.port(18usize))
            .field("port[19]", &self.port(19usize))
            .field("port[20]", &self.port(20usize))
            .field("port[21]", &self.port(21usize))
            .field("port[22]", &self.port(22usize))
            .field("port[23]", &self.port(23usize))
            .field("port[24]", &self.port(24usize))
            .field("port[25]", &self.port(25usize))
            .field("port[26]", &self.port(26usize))
            .field("port[27]", &self.port(27usize))
            .field("port[28]", &self.port(28usize))
            .field("port[29]", &self.port(29usize))
            .field("port[30]", &self.port(30usize))
            .field("port[31]", &self.port(31usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pin {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pin {{ port[0]: {=bool:?}, port[1]: {=bool:?}, port[2]: {=bool:?}, port[3]: {=bool:?}, port[4]: {=bool:?}, port[5]: {=bool:?}, port[6]: {=bool:?}, port[7]: {=bool:?}, port[8]: {=bool:?}, port[9]: {=bool:?}, port[10]: {=bool:?}, port[11]: {=bool:?}, port[12]: {=bool:?}, port[13]: {=bool:?}, port[14]: {=bool:?}, port[15]: {=bool:?}, port[16]: {=bool:?}, port[17]: {=bool:?}, port[18]: {=bool:?}, port[19]: {=bool:?}, port[20]: {=bool:?}, port[21]: {=bool:?}, port[22]: {=bool:?}, port[23]: {=bool:?}, port[24]: {=bool:?}, port[25]: {=bool:?}, port[26]: {=bool:?}, port[27]: {=bool:?}, port[28]: {=bool:?}, port[29]: {=bool:?}, port[30]: {=bool:?}, port[31]: {=bool:?} }}",
            self.port(0usize),
            self.port(1usize),
            self.port(2usize),
            self.port(3usize),
            self.port(4usize),
            self.port(5usize),
            self.port(6usize),
            self.port(7usize),
            self.port(8usize),
            self.port(9usize),
            self.port(10usize),
            self.port(11usize),
            self.port(12usize),
            self.port(13usize),
            self.port(14usize),
            self.port(15usize),
            self.port(16usize),
            self.port(17usize),
            self.port(18usize),
            self.port(19usize),
            self.port(20usize),
            self.port(21usize),
            self.port(22usize),
            self.port(23usize),
            self.port(24usize),
            self.port(25usize),
            self.port(26usize),
            self.port(27usize),
            self.port(28usize),
            self.port(29usize),
            self.port(30usize),
            self.port(31usize)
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
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Enable port 0/1 pin for group interrupt. Bit n corresponds to pin P0/1_n of port 0/1. 0 = the port 0/1 pin is disabled and does not contribute to the grouped interrupt. 1 = the port 0/1 pin is enabled and contributes to the grouped interrupt."]
    #[inline(always)]
    pub const fn set_ena(&mut self, n: usize, val: bool) {
        assert!(n < 32usize);
        let offs = 0usize + n * 1usize;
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
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Configure pin polarity of port pins for group interrupt. Bit n corresponds to pin P0/1_n of port 0/1 . 0 = the pin is active LOW. If the level on this pin is LOW, the pin contributes to the group interrupt. 1 = the pin is active HIGH. If the level on this pin is HIGH, the pin contributes to the group interrupt."]
    #[inline(always)]
    pub const fn set_pol(&mut self, n: usize, val: bool) {
        assert!(n < 32usize);
        let offs = 0usize + n * 1usize;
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
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Rising edge detect. Bit n detects the rising edge of the pin selected in PINTSELn. Read 0: No rising edge has been detected on this pin since Reset or the last time a one was written to this bit. Write 0: no operation. Read 1: a rising edge has been detected since Reset or the last time a one was written to this bit. Write 1: clear rising edge detection for this pin."]
    #[inline(always)]
    pub const fn set_rdet(&mut self, n: usize, val: bool) {
        assert!(n < 8usize);
        let offs = 0usize + n * 1usize;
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
    pub const fn set(&self, n: usize) -> bool {
        assert!(n < 32usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Read or set output bits. 0 = Read: output bit: write: no operation. 1 = Read: output bit; write: set output bit."]
    #[inline(always)]
    pub const fn set_set(&mut self, n: usize, val: bool) {
        assert!(n < 32usize);
        let offs = 0usize + n * 1usize;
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
            .field("set[0]", &self.set(0usize))
            .field("set[1]", &self.set(1usize))
            .field("set[2]", &self.set(2usize))
            .field("set[3]", &self.set(3usize))
            .field("set[4]", &self.set(4usize))
            .field("set[5]", &self.set(5usize))
            .field("set[6]", &self.set(6usize))
            .field("set[7]", &self.set(7usize))
            .field("set[8]", &self.set(8usize))
            .field("set[9]", &self.set(9usize))
            .field("set[10]", &self.set(10usize))
            .field("set[11]", &self.set(11usize))
            .field("set[12]", &self.set(12usize))
            .field("set[13]", &self.set(13usize))
            .field("set[14]", &self.set(14usize))
            .field("set[15]", &self.set(15usize))
            .field("set[16]", &self.set(16usize))
            .field("set[17]", &self.set(17usize))
            .field("set[18]", &self.set(18usize))
            .field("set[19]", &self.set(19usize))
            .field("set[20]", &self.set(20usize))
            .field("set[21]", &self.set(21usize))
            .field("set[22]", &self.set(22usize))
            .field("set[23]", &self.set(23usize))
            .field("set[24]", &self.set(24usize))
            .field("set[25]", &self.set(25usize))
            .field("set[26]", &self.set(26usize))
            .field("set[27]", &self.set(27usize))
            .field("set[28]", &self.set(28usize))
            .field("set[29]", &self.set(29usize))
            .field("set[30]", &self.set(30usize))
            .field("set[31]", &self.set(31usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Set {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Set {{ set[0]: {=bool:?}, set[1]: {=bool:?}, set[2]: {=bool:?}, set[3]: {=bool:?}, set[4]: {=bool:?}, set[5]: {=bool:?}, set[6]: {=bool:?}, set[7]: {=bool:?}, set[8]: {=bool:?}, set[9]: {=bool:?}, set[10]: {=bool:?}, set[11]: {=bool:?}, set[12]: {=bool:?}, set[13]: {=bool:?}, set[14]: {=bool:?}, set[15]: {=bool:?}, set[16]: {=bool:?}, set[17]: {=bool:?}, set[18]: {=bool:?}, set[19]: {=bool:?}, set[20]: {=bool:?}, set[21]: {=bool:?}, set[22]: {=bool:?}, set[23]: {=bool:?}, set[24]: {=bool:?}, set[25]: {=bool:?}, set[26]: {=bool:?}, set[27]: {=bool:?}, set[28]: {=bool:?}, set[29]: {=bool:?}, set[30]: {=bool:?}, set[31]: {=bool:?} }}",
            self.set(0usize),
            self.set(1usize),
            self.set(2usize),
            self.set(3usize),
            self.set(4usize),
            self.set(5usize),
            self.set(6usize),
            self.set(7usize),
            self.set(8usize),
            self.set(9usize),
            self.set(10usize),
            self.set(11usize),
            self.set(12usize),
            self.set(13usize),
            self.set(14usize),
            self.set(15usize),
            self.set(16usize),
            self.set(17usize),
            self.set(18usize),
            self.set(19usize),
            self.set(20usize),
            self.set(21usize),
            self.set(22usize),
            self.set(23usize),
            self.set(24usize),
            self.set(25usize),
            self.set(26usize),
            self.set(27usize),
            self.set(28usize),
            self.set(29usize),
            self.set(30usize),
            self.set(31usize)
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
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Ones written to this address set bits in the IENF, thus enabling interrupts. Bit n sets bit n in the IENF register. 0 = No operation. 1 = Select HIGH-active interrupt or enable falling edge interrupt."]
    #[inline(always)]
    pub const fn set_setenaf(&mut self, n: usize, val: bool) {
        assert!(n < 8usize);
        let offs = 0usize + n * 1usize;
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
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Ones written to this address set bits in the PINTEN_R, thus enabling interrupts. Bit n sets bit n in the PINTEN_R register. 0 = No operation. 1 = Enable rising edge or level interrupt."]
    #[inline(always)]
    pub const fn set_setenrl(&mut self, n: usize, val: bool) {
        assert!(n < 8usize);
        let offs = 0usize + n * 1usize;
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

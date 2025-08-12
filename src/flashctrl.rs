#[doc = "Flash controller"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Flashctrl {
    ptr: *mut u8,
}
unsafe impl Send for Flashctrl {}
unsafe impl Sync for Flashctrl {}
impl Flashctrl {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Flash memory access time configuration register"]
    #[inline(always)]
    pub const fn flashcfg(self) -> crate::common::Reg<regs::Flashcfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x10usize) as _) }
    }
    #[doc = "Signature start address register"]
    #[inline(always)]
    pub const fn fmsstart(self) -> crate::common::Reg<regs::Fmsstart, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x20usize) as _) }
    }
    #[doc = "Signature stop-address register"]
    #[inline(always)]
    pub const fn fmsstop(self) -> crate::common::Reg<regs::Fmsstop, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x24usize) as _) }
    }
    #[doc = "Word 0 \\[31:0\\]"]
    #[inline(always)]
    pub const fn fmsw0(self) -> crate::common::Reg<u32, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x2cusize) as _) }
    }
    #[doc = "Word 1 \\[63:32\\]"]
    #[inline(always)]
    pub const fn fmsw1(self) -> crate::common::Reg<u32, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x30usize) as _) }
    }
    #[doc = "Word 2 \\[95:64\\]"]
    #[inline(always)]
    pub const fn fmsw2(self) -> crate::common::Reg<u32, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x34usize) as _) }
    }
    #[doc = "Word 3 \\[127:96\\]"]
    #[inline(always)]
    pub const fn fmsw3(self) -> crate::common::Reg<u32, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x38usize) as _) }
    }
    #[doc = "EEPROM BIST start address register"]
    #[inline(always)]
    pub const fn eemsstart(self) -> crate::common::Reg<regs::Eemsstart, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x9cusize) as _) }
    }
    #[doc = "EEPROM BIST stop address register"]
    #[inline(always)]
    pub const fn eemsstop(self) -> crate::common::Reg<regs::Eemsstop, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0xa0usize) as _) }
    }
    #[doc = "EEPROM 24-bit BIST signature register"]
    #[inline(always)]
    pub const fn eemssig(self) -> crate::common::Reg<regs::Eemssig, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0xa4usize) as _) }
    }
    #[doc = "Signature generation status register"]
    #[inline(always)]
    pub const fn fmstat(self) -> crate::common::Reg<regs::Fmstat, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x0fe0usize) as _) }
    }
    #[doc = "Signature generation status clear register"]
    #[inline(always)]
    pub const fn fmstatclr(self) -> crate::common::Reg<regs::Fmstatclr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x0fe8usize) as _) }
    }
}
pub mod regs;
pub mod vals;

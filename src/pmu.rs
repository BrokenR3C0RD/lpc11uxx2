#[doc = "Power Management Unit (PMU)"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pmu {
    ptr: *mut u8,
}
unsafe impl Send for Pmu {}
unsafe impl Sync for Pmu {}
impl Pmu {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Power control register"]
    #[inline(always)]
    pub const fn pcon(self) -> crate::common::Reg<regs::Pcon, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x0usize) as _) }
    }
    #[doc = "General purpose register 0"]
    #[inline(always)]
    pub const fn gpreg(self, n: usize) -> crate::common::Reg<u32, crate::common::RW> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x04usize + n * 4usize) as _) }
    }
    #[doc = "General purpose register 4"]
    #[inline(always)]
    pub const fn gpreg4(self) -> crate::common::Reg<regs::Gpreg4, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x14usize) as _) }
    }
}
pub mod regs;
pub mod vals;

#[doc = "GPIO port"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Gpio {
    ptr: *mut u8,
}
unsafe impl Send for Gpio {}
unsafe impl Sync for Gpio {}
impl Gpio {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Byte pin registers port 0; pins PIO0_0 to PIO0_31"]
    #[inline(always)]
    pub const fn b(self, n: usize) -> crate::common::Reg<regs::B0, crate::common::RW> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(n * 32usize) as _) }
    }
    #[doc = "Word pin registers port 0"]
    #[inline(always)]
    pub const fn w(self, n: usize) -> crate::common::Reg<u32, crate::common::RW> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x1000usize + n * 128usize) as _) }
    }
    #[inline(always)]
    pub const fn port(self, n: usize) -> Port {
        assert!(n < 2usize);
        unsafe { Port::from_ptr(self.ptr.add(0x2000usize + n * 4usize) as _) }
    }
}
#[doc = "GPIO group interrupt"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct GroupInt {
    ptr: *mut u8,
}
unsafe impl Send for GroupInt {}
unsafe impl Sync for GroupInt {}
impl GroupInt {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "GPIO grouped interrupt control register"]
    #[inline(always)]
    pub const fn ctrl(self) -> crate::common::Reg<regs::Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x0usize) as _) }
    }
    #[doc = "GPIO grouped interrupt port 0 polarity register"]
    #[inline(always)]
    pub const fn port_pol(self, n: usize) -> crate::common::Reg<regs::PortPol, crate::common::RW> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x20usize + n * 4usize) as _) }
    }
    #[doc = "GPIO grouped interrupt port 0/1 enable register"]
    #[inline(always)]
    pub const fn port_ena(self, n: usize) -> crate::common::Reg<regs::PortEna, crate::common::RW> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x40usize + n * 4usize) as _) }
    }
}
#[doc = "GPIO pin interrupt"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct PinInt {
    ptr: *mut u8,
}
unsafe impl Send for PinInt {}
unsafe impl Sync for PinInt {}
impl PinInt {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Pin Interrupt Mode register"]
    #[inline(always)]
    pub const fn isel(self) -> crate::common::Reg<regs::Isel, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x0usize) as _) }
    }
    #[doc = "Pin Interrupt Enable (Rising) register"]
    #[inline(always)]
    pub const fn ienr(self) -> crate::common::Reg<regs::Ienr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x04usize) as _) }
    }
    #[doc = "Set Pin Interrupt Enable (Rising) register"]
    #[inline(always)]
    pub const fn sienr(self) -> crate::common::Reg<regs::Sienr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x08usize) as _) }
    }
    #[doc = "Clear Pin Interrupt Enable (Rising) register"]
    #[inline(always)]
    pub const fn cienr(self) -> crate::common::Reg<regs::Cienr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x0cusize) as _) }
    }
    #[doc = "Pin Interrupt Enable Falling Edge / Active Level register"]
    #[inline(always)]
    pub const fn ienf(self) -> crate::common::Reg<regs::Ienf, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x10usize) as _) }
    }
    #[doc = "Set Pin Interrupt Enable Falling Edge / Active Level register"]
    #[inline(always)]
    pub const fn sienf(self) -> crate::common::Reg<regs::Sienf, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x14usize) as _) }
    }
    #[doc = "Clear Pin Interrupt Enable Falling Edge / Active Level address"]
    #[inline(always)]
    pub const fn cienf(self) -> crate::common::Reg<regs::Cienf, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x18usize) as _) }
    }
    #[doc = "Pin Interrupt Rising Edge register"]
    #[inline(always)]
    pub const fn rise(self) -> crate::common::Reg<regs::Rise, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x1cusize) as _) }
    }
    #[doc = "Pin Interrupt Falling Edge register"]
    #[inline(always)]
    pub const fn fall(self) -> crate::common::Reg<regs::Fall, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x20usize) as _) }
    }
    #[doc = "Pin Interrupt Status register"]
    #[inline(always)]
    pub const fn ist(self) -> crate::common::Reg<regs::Ist, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x24usize) as _) }
    }
}
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Port {
    ptr: *mut u8,
}
unsafe impl Send for Port {}
unsafe impl Sync for Port {}
impl Port {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Direction registers port n"]
    #[inline(always)]
    pub const fn dir(self) -> crate::common::Reg<regs::Dir, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x0usize) as _) }
    }
    #[doc = "Mask register port n"]
    #[inline(always)]
    pub const fn mask(self) -> crate::common::Reg<regs::Mask, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x80usize) as _) }
    }
    #[doc = "Portpin register port n"]
    #[inline(always)]
    pub const fn pin(self) -> crate::common::Reg<regs::Pin, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x0100usize) as _) }
    }
    #[doc = "Masked port register port n"]
    #[inline(always)]
    pub const fn mpin(self) -> crate::common::Reg<regs::Mpin, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x0180usize) as _) }
    }
    #[doc = "Write: Set register for port n Read: output bits for port n."]
    #[inline(always)]
    pub const fn set(self) -> crate::common::Reg<regs::Set, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x0200usize) as _) }
    }
    #[doc = "Clear port n"]
    #[inline(always)]
    pub const fn clr(self) -> crate::common::Reg<regs::Clr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x0280usize) as _) }
    }
    #[doc = "Toggle port n"]
    #[inline(always)]
    pub const fn not(self) -> crate::common::Reg<regs::Not, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x02fcusize) as _) }
    }
}
pub mod regs;
pub mod vals;

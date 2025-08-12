#[doc = "I/O configuration Modification"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Iocon {
    ptr: *mut u8,
}
unsafe impl Send for Iocon {}
unsafe impl Sync for Iocon {}
impl Iocon {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "I/O configuration for pin RESET/PIO0_0"]
    #[inline(always)]
    pub const fn pio0_0(self) -> crate::common::Reg<regs::Pio0_0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x0usize) as _) }
    }
    #[inline(always)]
    pub const fn port0(self) -> regs::Port0 {
        unsafe { regs::Port0::from_ptr(self.ptr.add(0x0usize) as _) }
    }
    #[doc = "I/O configuration for pin PIO0_1/CLKOUT/CT32B0_MAT2/USB_FTOGGLE"]
    #[inline(always)]
    pub const fn pio0_1(self) -> crate::common::Reg<regs::Pio0_1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x04usize) as _) }
    }
    #[doc = "I/O configuration for pin PIO0_2/SSEL0/CT16B0_CAP0"]
    #[inline(always)]
    pub const fn pio0_2(self) -> crate::common::Reg<regs::Pio0_2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x08usize) as _) }
    }
    #[doc = "I/O configuration for pin PIO0_3/USB_VBUS"]
    #[inline(always)]
    pub const fn pio0_3(self) -> crate::common::Reg<regs::Pio0_3, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x0cusize) as _) }
    }
    #[doc = "I/O configuration for pin PIO0_4/SCL"]
    #[inline(always)]
    pub const fn pio0_4(self) -> crate::common::Reg<regs::Pio0_4, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x10usize) as _) }
    }
    #[doc = "I/O configuration for pin PIO0_5/SDA"]
    #[inline(always)]
    pub const fn pio0_5(self) -> crate::common::Reg<regs::Pio0_5, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x14usize) as _) }
    }
    #[doc = "I/O configuration for pin PIO0_6/USB_CONNECT/SCK0"]
    #[inline(always)]
    pub const fn pio0_6(self) -> crate::common::Reg<regs::Pio0_6, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x18usize) as _) }
    }
    #[doc = "I/O configuration for pin PIO0_7/CTS"]
    #[inline(always)]
    pub const fn pio0_7(self) -> crate::common::Reg<regs::Pio0_7, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x1cusize) as _) }
    }
    #[doc = "I/O configuration for pin PIO0_8/MISO0/CT16B0_MAT0"]
    #[inline(always)]
    pub const fn pio0_8(self) -> crate::common::Reg<regs::Pio0_8, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x20usize) as _) }
    }
    #[doc = "I/O configuration for pin PIO0_9/MOSI0/CT16B0_MAT1"]
    #[inline(always)]
    pub const fn pio0_9(self) -> crate::common::Reg<regs::Pio0_9, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x24usize) as _) }
    }
    #[doc = "I/O configuration for pin SWCLK/PIO0_10/ SCK0/CT16B0_MAT2"]
    #[inline(always)]
    pub const fn pio0_10(self) -> crate::common::Reg<regs::Pio0_10, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x28usize) as _) }
    }
    #[doc = "I/O configuration for pin TDI/PIO0_11/AD0/CT32B0_MAT3"]
    #[inline(always)]
    pub const fn pio0_11(self) -> crate::common::Reg<regs::Pio0_11, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x2cusize) as _) }
    }
    #[doc = "I/O configuration for pin TMS/PIO0_12/AD1/CT32B1_CAP0"]
    #[inline(always)]
    pub const fn pio0_12(self) -> crate::common::Reg<regs::Pio0_12, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x30usize) as _) }
    }
    #[doc = "I/O configuration for pin TDO/PIO0_13/AD2/CT32B1_MAT0"]
    #[inline(always)]
    pub const fn pio0_13(self) -> crate::common::Reg<regs::Pio0_13, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x34usize) as _) }
    }
    #[doc = "I/O configuration for pin TRST/PIO0_14/AD3/CT32B1_MAT1"]
    #[inline(always)]
    pub const fn pio0_14(self) -> crate::common::Reg<regs::Pio0_14, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x38usize) as _) }
    }
    #[doc = "I/O configuration for pin SWDIO/PIO0_15/AD4/CT32B1_MAT2"]
    #[inline(always)]
    pub const fn pio0_15(self) -> crate::common::Reg<regs::Pio0_15, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x3cusize) as _) }
    }
    #[doc = "I/O configuration for pin PIO0_16/AD5/CT32B1_MAT3/ WAKEUP"]
    #[inline(always)]
    pub const fn pio0_16(self) -> crate::common::Reg<regs::Pio0_16, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x40usize) as _) }
    }
    #[doc = "I/O configuration for pin PIO0_17/RTS/CT32B0_CAP0/SCLK"]
    #[inline(always)]
    pub const fn pio0_17(self) -> crate::common::Reg<regs::Pio0_17, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x44usize) as _) }
    }
    #[doc = "I/O configuration for pin PIO0_18/RXD/CT32B0_MAT0"]
    #[inline(always)]
    pub const fn pio0_18(self) -> crate::common::Reg<regs::Pio0_18, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x48usize) as _) }
    }
    #[doc = "I/O configuration for pin PIO0_19/TXD/CT32B0_MAT1"]
    #[inline(always)]
    pub const fn pio0_19(self) -> crate::common::Reg<regs::Pio0_19, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x4cusize) as _) }
    }
    #[doc = "I/O configuration for pin PIO0_20/CT16B1_CAP0"]
    #[inline(always)]
    pub const fn pio0_20(self) -> crate::common::Reg<regs::Pio0_20, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x50usize) as _) }
    }
    #[doc = "I/O configuration for pin PIO0_21/CT16B1_MAT0/MOSI1"]
    #[inline(always)]
    pub const fn pio0_21(self) -> crate::common::Reg<regs::Pio0_21, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x54usize) as _) }
    }
    #[doc = "I/O configuration for pin PIO0_22/AD6/CT16B1_MAT1/MISO1"]
    #[inline(always)]
    pub const fn pio0_22(self) -> crate::common::Reg<regs::Pio0_22, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x58usize) as _) }
    }
    #[doc = "I/O configuration for pin PIO0_23/AD7"]
    #[inline(always)]
    pub const fn pio0_23(self) -> crate::common::Reg<regs::Pio0_23, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x5cusize) as _) }
    }
    #[doc = "I/O configuration for pin PIO1_0/CT32B1_MAT0"]
    #[inline(always)]
    pub const fn pio1_0(self) -> crate::common::Reg<regs::Pio1_0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x60usize) as _) }
    }
    #[inline(always)]
    pub const fn port1(self) -> regs::Port1 {
        unsafe { regs::Port1::from_ptr(self.ptr.add(0x60usize) as _) }
    }
    #[doc = "I/O configuration for pin PIO1_1/CT32B1_MAT1"]
    #[inline(always)]
    pub const fn pio1_1(self) -> crate::common::Reg<regs::Pio1_1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x64usize) as _) }
    }
    #[doc = "I/O configuration for pin PIO1_2/CT32B1_MAT2"]
    #[inline(always)]
    pub const fn pio1_2(self) -> crate::common::Reg<regs::Pio1_2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x68usize) as _) }
    }
    #[doc = "I/O configuration for pin PIO1_3/CT32B1_MAT3"]
    #[inline(always)]
    pub const fn pio1_3(self) -> crate::common::Reg<regs::Pio1_3, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x6cusize) as _) }
    }
    #[doc = "I/O configuration for pin PIO1_4/CT32B1_CAP0"]
    #[inline(always)]
    pub const fn pio1_4(self) -> crate::common::Reg<regs::Pio1_4, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x70usize) as _) }
    }
    #[doc = "I/O configuration for pin PIO1_5/CT32B1_CAP1"]
    #[inline(always)]
    pub const fn pio1_5(self) -> crate::common::Reg<regs::Pio1_5, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x74usize) as _) }
    }
    #[doc = "I/O configuration for pin PIO1_6"]
    #[inline(always)]
    pub const fn pio1_6(self) -> crate::common::Reg<regs::Pio1_6, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x78usize) as _) }
    }
    #[doc = "I/O configuration for pin PIO1_7"]
    #[inline(always)]
    pub const fn pio1_7(self) -> crate::common::Reg<regs::Pio1_7, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x7cusize) as _) }
    }
    #[doc = "I/O configuration for pin PIO1_8"]
    #[inline(always)]
    pub const fn pio1_8(self) -> crate::common::Reg<regs::Pio1_8, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x80usize) as _) }
    }
    #[doc = "I/O configuration for pin PIO1_9"]
    #[inline(always)]
    pub const fn pio1_9(self) -> crate::common::Reg<regs::Pio1_9, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x84usize) as _) }
    }
    #[doc = "I/O configuration for pin PIO1_10"]
    #[inline(always)]
    pub const fn pio1_10(self) -> crate::common::Reg<regs::Pio1_10, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x88usize) as _) }
    }
    #[doc = "I/O configuration for pin PIO1_11"]
    #[inline(always)]
    pub const fn pio1_11(self) -> crate::common::Reg<regs::Pio1_11, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x8cusize) as _) }
    }
    #[doc = "I/O configuration for pin PIO1_12"]
    #[inline(always)]
    pub const fn pio1_12(self) -> crate::common::Reg<regs::Pio1_12, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x90usize) as _) }
    }
    #[doc = "I/O configuration for pin PIO1_13/DTR/CT16B0_MAT0/TXD"]
    #[inline(always)]
    pub const fn pio1_13(self) -> crate::common::Reg<regs::Pio1_13, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x94usize) as _) }
    }
    #[doc = "I/O configuration for pin PIO1_14/DSR/CT16B0_MAT1/RXD"]
    #[inline(always)]
    pub const fn pio1_14(self) -> crate::common::Reg<regs::Pio1_14, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x98usize) as _) }
    }
    #[doc = "I/O configuration for pin PIO1_15/DCD/ CT16B0_MAT2/SCK1"]
    #[inline(always)]
    pub const fn pio1_15(self) -> crate::common::Reg<regs::Pio1_15, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x9cusize) as _) }
    }
    #[doc = "I/O configuration for pin PIO1_16/RI/CT16B0_CAP0"]
    #[inline(always)]
    pub const fn pio1_16(self) -> crate::common::Reg<regs::Pio1_16, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0xa0usize) as _) }
    }
    #[doc = "I/O configuration for PIO1_17/CT16B0_CAP1/RXD"]
    #[inline(always)]
    pub const fn pio1_17(self) -> crate::common::Reg<regs::Pio1_17, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0xa4usize) as _) }
    }
    #[doc = "I/O configuration for PIO1_18/CT16B1_CAP1/TXD"]
    #[inline(always)]
    pub const fn pio1_18(self) -> crate::common::Reg<regs::Pio1_18, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0xa8usize) as _) }
    }
    #[doc = "I/O configuration for pin PIO1_19/DTR/SSEL1"]
    #[inline(always)]
    pub const fn pio1_19(self) -> crate::common::Reg<regs::Pio1_19, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0xacusize) as _) }
    }
    #[doc = "I/O configuration for pin PIO1_20/DSR/SCK1"]
    #[inline(always)]
    pub const fn pio1_20(self) -> crate::common::Reg<regs::Pio1_20, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0xb0usize) as _) }
    }
    #[doc = "I/O configuration for pin PIO1_21/DCD/MISO1"]
    #[inline(always)]
    pub const fn pio1_21(self) -> crate::common::Reg<regs::Pio1_21, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0xb4usize) as _) }
    }
    #[doc = "I/O configuration for pin PIO1_22/RI/MOSI1"]
    #[inline(always)]
    pub const fn pio1_22(self) -> crate::common::Reg<regs::Pio1_22, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0xb8usize) as _) }
    }
    #[doc = "I/O configuration for pin PIO1_23/CT16B1_MAT1/SSEL1"]
    #[inline(always)]
    pub const fn pio1_23(self) -> crate::common::Reg<regs::Pio1_23, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0xbcusize) as _) }
    }
    #[doc = "I/O configuration for pin PIO1_24/ CT32B0_MAT0"]
    #[inline(always)]
    pub const fn pio1_24(self) -> crate::common::Reg<regs::Pio1_24, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0xc0usize) as _) }
    }
    #[doc = "I/O configuration for pin PIO1_25/CT32B0_MAT1"]
    #[inline(always)]
    pub const fn pio1_25(self) -> crate::common::Reg<regs::Pio1_25, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0xc4usize) as _) }
    }
    #[doc = "I/O configuration for pin PIO1_26/CT32B0_MAT2/ RXD"]
    #[inline(always)]
    pub const fn pio1_26(self) -> crate::common::Reg<regs::Pio1_26, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0xc8usize) as _) }
    }
    #[doc = "I/O configuration for pin PIO1_27/CT32B0_MAT3/ TXD"]
    #[inline(always)]
    pub const fn pio1_27(self) -> crate::common::Reg<regs::Pio1_27, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0xccusize) as _) }
    }
    #[doc = "I/O configuration for pin PIO1_28/CT32B0_CAP0/ SCLK"]
    #[inline(always)]
    pub const fn pio1_28(self) -> crate::common::Reg<regs::Pio1_28, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0xd0usize) as _) }
    }
    #[doc = "I/O configuration for pin PIO1_29/SCK0/ CT32B0_CAP1"]
    #[inline(always)]
    pub const fn pio1_29(self) -> crate::common::Reg<regs::Pio1_29, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0xd4usize) as _) }
    }
    #[doc = "I/O configuration for pin PIO1_31"]
    #[inline(always)]
    pub const fn pio1_31(self) -> crate::common::Reg<regs::Pio1_31, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0xdcusize) as _) }
    }
}
pub mod regs;
pub mod vals;

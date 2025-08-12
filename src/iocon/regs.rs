#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Port0 {
    ptr: *mut u8,
}
unsafe impl Send for Port0 {}
unsafe impl Sync for Port0 {}
impl Port0 {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[inline(always)]
    pub const fn p(self, n: usize) -> crate::common::Reg<Pio, crate::common::RW> {
        assert!(n < 24usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x0usize + n * 4usize) as _) }
    }
}
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Port1 {
    ptr: *mut u8,
}
unsafe impl Send for Port1 {}
unsafe impl Sync for Port1 {}
impl Port1 {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[inline(always)]
    pub const fn p(self, n: usize) -> crate::common::Reg<Pio, crate::common::RW> {
        assert!(n < 32usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.add(0x0usize + n * 4usize) as _) }
    }
}
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio(pub u32);
impl Pio {
    #[doc = "Selects pin function"]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x07;
        val as u8
    }
    #[doc = "Selects pin function"]
    #[inline(always)]
    pub const fn set_func(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input."]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input."]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Selects Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn admode(&self) -> super::vals::Admode {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Admode::from_bits(val as u8)
    }
    #[doc = "Selects Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_admode(&mut self, val: super::vals::Admode) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Selects 10 ns input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filter(&self) -> super::vals::Filtr {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Filtr::from_bits(val as u8)
    }
    #[doc = "Selects 10 ns input glitch filter."]
    #[inline(always)]
    pub const fn set_filter(&mut self, val: super::vals::Filtr) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Selects I2C mode (see Section 7.3.8). Select Standard mode (I2CMODE = 00, default) or Standard I/O functionality (I2CMODE = 01) if the pin function is GPIO (FUNC = 000)."]
    #[must_use]
    #[inline(always)]
    pub const fn i2cmode(&self) -> super::vals::I2cmode {
        let val = (self.0 >> 8usize) & 0x03;
        super::vals::I2cmode::from_bits(val as u8)
    }
    #[doc = "Selects I2C mode (see Section 7.3.8). Select Standard mode (I2CMODE = 00, default) or Standard I/O functionality (I2CMODE = 01) if the pin function is GPIO (FUNC = 000)."]
    #[inline(always)]
    pub const fn set_i2cmode(&mut self, val: super::vals::I2cmode) {
        self.0 = (self.0 & !(0x03 << 8usize)) | (((val.to_bits() as u32) & 0x03) << 8usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio {
    #[inline(always)]
    fn default() -> Pio {
        Pio(0)
    }
}
impl core::fmt::Debug for Pio {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("admode", &self.admode())
            .field("filter", &self.filter())
            .field("i2cmode", &self.i2cmode())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio {{ func: {=u8:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, admode: {:?}, filter: {:?}, i2cmode: {:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.admode(),
            self.filter(),
            self.i2cmode(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin RESET/PIO0_0"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio0_0(pub u32);
impl Pio0_0 {
    #[doc = "Selects pin function. Values 0x2 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio0_0 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio0_0::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x2 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio0_0) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio0_0 {
    #[inline(always)]
    fn default() -> Pio0_0 {
        Pio0_0(0)
    }
}
impl core::fmt::Debug for Pio0_0 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio0_0")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio0_0 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio0_0 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO0_1/CLKOUT/CT32B0_MAT2/USB_FTOGGLE"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio0_1(pub u32);
impl Pio0_1 {
    #[doc = "Selects pin function. Values 0x4 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio0_1 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio0_1::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x4 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio0_1) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio0_1 {
    #[inline(always)]
    fn default() -> Pio0_1 {
        Pio0_1(0)
    }
}
impl core::fmt::Debug for Pio0_1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio0_1")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio0_1 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio0_1 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin SWCLK/PIO0_10/ SCK0/CT16B0_MAT2"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio0_10(pub u32);
impl Pio0_10 {
    #[doc = "Selects pin function. Values 0x4 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio0_10 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio0_10::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x4 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio0_10) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio0_10 {
    #[inline(always)]
    fn default() -> Pio0_10 {
        Pio0_10(0)
    }
}
impl core::fmt::Debug for Pio0_10 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio0_10")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio0_10 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio0_10 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin TDI/PIO0_11/AD0/CT32B0_MAT3"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio0_11(pub u32);
impl Pio0_11 {
    #[doc = "Selects pin function. Values 0x4 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio0_11 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio0_11::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x4 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio0_11) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Selects Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn admode(&self) -> super::vals::Admode {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Admode::from_bits(val as u8)
    }
    #[doc = "Selects Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_admode(&mut self, val: super::vals::Admode) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Selects 10 ns input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filtr(&self) -> super::vals::Filtr {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Filtr::from_bits(val as u8)
    }
    #[doc = "Selects 10 ns input glitch filter."]
    #[inline(always)]
    pub const fn set_filtr(&mut self, val: super::vals::Filtr) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio0_11 {
    #[inline(always)]
    fn default() -> Pio0_11 {
        Pio0_11(0)
    }
}
impl core::fmt::Debug for Pio0_11 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio0_11")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("admode", &self.admode())
            .field("filtr", &self.filtr())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio0_11 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio0_11 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, admode: {:?}, filtr: {:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.admode(),
            self.filtr(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin TMS/PIO0_12/AD1/CT32B1_CAP0"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio0_12(pub u32);
impl Pio0_12 {
    #[doc = "Selects pin function. Values 0x4 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio0_12 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio0_12::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x4 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio0_12) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Selects Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn admode(&self) -> super::vals::Admode {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Admode::from_bits(val as u8)
    }
    #[doc = "Selects Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_admode(&mut self, val: super::vals::Admode) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Selects 10 ns input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filtr(&self) -> super::vals::Filtr {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Filtr::from_bits(val as u8)
    }
    #[doc = "Selects 10 ns input glitch filter."]
    #[inline(always)]
    pub const fn set_filtr(&mut self, val: super::vals::Filtr) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio0_12 {
    #[inline(always)]
    fn default() -> Pio0_12 {
        Pio0_12(0)
    }
}
impl core::fmt::Debug for Pio0_12 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio0_12")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("admode", &self.admode())
            .field("filtr", &self.filtr())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio0_12 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio0_12 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, admode: {:?}, filtr: {:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.admode(),
            self.filtr(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin TDO/PIO0_13/AD2/CT32B1_MAT0"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio0_13(pub u32);
impl Pio0_13 {
    #[doc = "Selects pin function. Values 0x4 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio0_13 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio0_13::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x4 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio0_13) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Selects Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn admode(&self) -> super::vals::Admode {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Admode::from_bits(val as u8)
    }
    #[doc = "Selects Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_admode(&mut self, val: super::vals::Admode) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Selects 10 ns input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filtr(&self) -> super::vals::Filtr {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Filtr::from_bits(val as u8)
    }
    #[doc = "Selects 10 ns input glitch filter."]
    #[inline(always)]
    pub const fn set_filtr(&mut self, val: super::vals::Filtr) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio0_13 {
    #[inline(always)]
    fn default() -> Pio0_13 {
        Pio0_13(0)
    }
}
impl core::fmt::Debug for Pio0_13 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio0_13")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("admode", &self.admode())
            .field("filtr", &self.filtr())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio0_13 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio0_13 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, admode: {:?}, filtr: {:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.admode(),
            self.filtr(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin TRST/PIO0_14/AD3/CT32B1_MAT1"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio0_14(pub u32);
impl Pio0_14 {
    #[doc = "Selects pin function. Values 0x4 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio0_14 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio0_14::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x4 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio0_14) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Selects Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn admode(&self) -> super::vals::Admode {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Admode::from_bits(val as u8)
    }
    #[doc = "Selects Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_admode(&mut self, val: super::vals::Admode) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Selects 10 ns input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filtr(&self) -> super::vals::Filtr {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Filtr::from_bits(val as u8)
    }
    #[doc = "Selects 10 ns input glitch filter."]
    #[inline(always)]
    pub const fn set_filtr(&mut self, val: super::vals::Filtr) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio0_14 {
    #[inline(always)]
    fn default() -> Pio0_14 {
        Pio0_14(0)
    }
}
impl core::fmt::Debug for Pio0_14 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio0_14")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("admode", &self.admode())
            .field("filtr", &self.filtr())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio0_14 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio0_14 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, admode: {:?}, filtr: {:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.admode(),
            self.filtr(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin SWDIO/PIO0_15/AD4/CT32B1_MAT2"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio0_15(pub u32);
impl Pio0_15 {
    #[doc = "Selects pin function. Values 0x4 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio0_15 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio0_15::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x4 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio0_15) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Selects Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn admode(&self) -> super::vals::Admode {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Admode::from_bits(val as u8)
    }
    #[doc = "Selects Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_admode(&mut self, val: super::vals::Admode) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Selects 10 ns input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filtr(&self) -> super::vals::Filtr {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Filtr::from_bits(val as u8)
    }
    #[doc = "Selects 10 ns input glitch filter."]
    #[inline(always)]
    pub const fn set_filtr(&mut self, val: super::vals::Filtr) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio0_15 {
    #[inline(always)]
    fn default() -> Pio0_15 {
        Pio0_15(0)
    }
}
impl core::fmt::Debug for Pio0_15 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio0_15")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("admode", &self.admode())
            .field("filtr", &self.filtr())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio0_15 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio0_15 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, admode: {:?}, filtr: {:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.admode(),
            self.filtr(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO0_16/AD5/CT32B1_MAT3/ WAKEUP"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio0_16(pub u32);
impl Pio0_16 {
    #[doc = "Selects pin function. This pin functions as WAKEUP pin if the LPC11Uxx is in Deep power-down mode regardless of the value of FUNC. Values 0x3 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio0_16 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio0_16::from_bits(val as u8)
    }
    #[doc = "Selects pin function. This pin functions as WAKEUP pin if the LPC11Uxx is in Deep power-down mode regardless of the value of FUNC. Values 0x3 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio0_16) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Selects Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn admode(&self) -> super::vals::Admode {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Admode::from_bits(val as u8)
    }
    #[doc = "Selects Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_admode(&mut self, val: super::vals::Admode) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Selects 10 ns input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filtr(&self) -> super::vals::Filtr {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Filtr::from_bits(val as u8)
    }
    #[doc = "Selects 10 ns input glitch filter."]
    #[inline(always)]
    pub const fn set_filtr(&mut self, val: super::vals::Filtr) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio0_16 {
    #[inline(always)]
    fn default() -> Pio0_16 {
        Pio0_16(0)
    }
}
impl core::fmt::Debug for Pio0_16 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio0_16")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("admode", &self.admode())
            .field("filtr", &self.filtr())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio0_16 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio0_16 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, admode: {:?}, filtr: {:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.admode(),
            self.filtr(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO0_17/RTS/CT32B0_CAP0/SCLK"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio0_17(pub u32);
impl Pio0_17 {
    #[doc = "Selects pin function. Values 0x4 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio0_17 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio0_17::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x4 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio0_17) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio0_17 {
    #[inline(always)]
    fn default() -> Pio0_17 {
        Pio0_17(0)
    }
}
impl core::fmt::Debug for Pio0_17 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio0_17")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio0_17 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio0_17 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO0_18/RXD/CT32B0_MAT0"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio0_18(pub u32);
impl Pio0_18 {
    #[doc = "Selects pin function. Values 0x3 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio0_18 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio0_18::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x3 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio0_18) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio0_18 {
    #[inline(always)]
    fn default() -> Pio0_18 {
        Pio0_18(0)
    }
}
impl core::fmt::Debug for Pio0_18 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio0_18")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio0_18 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio0_18 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO0_19/TXD/CT32B0_MAT1"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio0_19(pub u32);
impl Pio0_19 {
    #[doc = "Selects pin function. Values 0x3 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio0_19 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio0_19::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x3 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio0_19) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio0_19 {
    #[inline(always)]
    fn default() -> Pio0_19 {
        Pio0_19(0)
    }
}
impl core::fmt::Debug for Pio0_19 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio0_19")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio0_19 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio0_19 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO0_2/SSEL0/CT16B0_CAP0"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio0_2(pub u32);
impl Pio0_2 {
    #[doc = "Selects pin function. Values 0x3 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio0_2 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio0_2::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x3 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio0_2) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio0_2 {
    #[inline(always)]
    fn default() -> Pio0_2 {
        Pio0_2(0)
    }
}
impl core::fmt::Debug for Pio0_2 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio0_2")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio0_2 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio0_2 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO0_20/CT16B1_CAP0"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio0_20(pub u32);
impl Pio0_20 {
    #[doc = "Selects pin function. Values 0x2 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio0_20 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio0_20::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x2 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio0_20) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio0_20 {
    #[inline(always)]
    fn default() -> Pio0_20 {
        Pio0_20(0)
    }
}
impl core::fmt::Debug for Pio0_20 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio0_20")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio0_20 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio0_20 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO0_21/CT16B1_MAT0/MOSI1"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio0_21(pub u32);
impl Pio0_21 {
    #[doc = "Selects pin function. Values 0x3 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio0_21 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio0_21::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x3 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio0_21) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio0_21 {
    #[inline(always)]
    fn default() -> Pio0_21 {
        Pio0_21(0)
    }
}
impl core::fmt::Debug for Pio0_21 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio0_21")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio0_21 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio0_21 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO0_22/AD6/CT16B1_MAT1/MISO1"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio0_22(pub u32);
impl Pio0_22 {
    #[doc = "Selects pin function. Values 0x4 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio0_22 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio0_22::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x4 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio0_22) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Selects Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn admode(&self) -> super::vals::Admode {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Admode::from_bits(val as u8)
    }
    #[doc = "Selects Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_admode(&mut self, val: super::vals::Admode) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Selects 10 ns input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filtr(&self) -> super::vals::Filtr {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Filtr::from_bits(val as u8)
    }
    #[doc = "Selects 10 ns input glitch filter."]
    #[inline(always)]
    pub const fn set_filtr(&mut self, val: super::vals::Filtr) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio0_22 {
    #[inline(always)]
    fn default() -> Pio0_22 {
        Pio0_22(0)
    }
}
impl core::fmt::Debug for Pio0_22 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio0_22")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("admode", &self.admode())
            .field("filtr", &self.filtr())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio0_22 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio0_22 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, admode: {:?}, filtr: {:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.admode(),
            self.filtr(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO0_23/AD7"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio0_23(pub u32);
impl Pio0_23 {
    #[doc = "Selects pin function. Values 0x2 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio0_23 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio0_23::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x2 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio0_23) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Selects Analog/Digital mode."]
    #[must_use]
    #[inline(always)]
    pub const fn admode(&self) -> super::vals::Admode {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Admode::from_bits(val as u8)
    }
    #[doc = "Selects Analog/Digital mode."]
    #[inline(always)]
    pub const fn set_admode(&mut self, val: super::vals::Admode) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
    #[doc = "Selects 10 ns input glitch filter."]
    #[must_use]
    #[inline(always)]
    pub const fn filtr(&self) -> super::vals::Filtr {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Filtr::from_bits(val as u8)
    }
    #[doc = "Selects 10 ns input glitch filter."]
    #[inline(always)]
    pub const fn set_filtr(&mut self, val: super::vals::Filtr) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio0_23 {
    #[inline(always)]
    fn default() -> Pio0_23 {
        Pio0_23(0)
    }
}
impl core::fmt::Debug for Pio0_23 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio0_23")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("admode", &self.admode())
            .field("filtr", &self.filtr())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio0_23 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio0_23 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, admode: {:?}, filtr: {:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.admode(),
            self.filtr(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO0_3/USB_VBUS"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio0_3(pub u32);
impl Pio0_3 {
    #[doc = "Selects pin function. Values 0x2 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio0_3 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio0_3::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x2 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio0_3) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio0_3 {
    #[inline(always)]
    fn default() -> Pio0_3 {
        Pio0_3(0)
    }
}
impl core::fmt::Debug for Pio0_3 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio0_3")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio0_3 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio0_3 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO0_4/SCL"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio0_4(pub u32);
impl Pio0_4 {
    #[doc = "Selects pin function. Values 0x2 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio0_4 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio0_4::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x2 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio0_4) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects I2C mode (see Section 7.3.8). Select Standard mode (I2CMODE = 00, default) or Standard I/O functionality (I2CMODE = 01) if the pin function is GPIO (FUNC = 000)."]
    #[must_use]
    #[inline(always)]
    pub const fn i2cmode(&self) -> super::vals::I2cmode {
        let val = (self.0 >> 8usize) & 0x03;
        super::vals::I2cmode::from_bits(val as u8)
    }
    #[doc = "Selects I2C mode (see Section 7.3.8). Select Standard mode (I2CMODE = 00, default) or Standard I/O functionality (I2CMODE = 01) if the pin function is GPIO (FUNC = 000)."]
    #[inline(always)]
    pub const fn set_i2cmode(&mut self, val: super::vals::I2cmode) {
        self.0 = (self.0 & !(0x03 << 8usize)) | (((val.to_bits() as u32) & 0x03) << 8usize);
    }
}
impl Default for Pio0_4 {
    #[inline(always)]
    fn default() -> Pio0_4 {
        Pio0_4(0)
    }
}
impl core::fmt::Debug for Pio0_4 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio0_4")
            .field("func", &self.func())
            .field("i2cmode", &self.i2cmode())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio0_4 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio0_4 {{ func: {:?}, i2cmode: {:?} }}",
            self.func(),
            self.i2cmode()
        )
    }
}
#[doc = "I/O configuration for pin PIO0_5/SDA"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio0_5(pub u32);
impl Pio0_5 {
    #[doc = "Selects pin function. Values 0x2 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio0_5 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio0_5::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x2 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio0_5) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects I2C mode (see Section 7.3.8). Select Standard mode (I2CMODE = 00, default) or Standard I/O functionality (I2CMODE = 01) if the pin function is GPIO (FUNC = 000)."]
    #[must_use]
    #[inline(always)]
    pub const fn i2cmode(&self) -> super::vals::I2cmode {
        let val = (self.0 >> 8usize) & 0x03;
        super::vals::I2cmode::from_bits(val as u8)
    }
    #[doc = "Selects I2C mode (see Section 7.3.8). Select Standard mode (I2CMODE = 00, default) or Standard I/O functionality (I2CMODE = 01) if the pin function is GPIO (FUNC = 000)."]
    #[inline(always)]
    pub const fn set_i2cmode(&mut self, val: super::vals::I2cmode) {
        self.0 = (self.0 & !(0x03 << 8usize)) | (((val.to_bits() as u32) & 0x03) << 8usize);
    }
}
impl Default for Pio0_5 {
    #[inline(always)]
    fn default() -> Pio0_5 {
        Pio0_5(0)
    }
}
impl core::fmt::Debug for Pio0_5 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio0_5")
            .field("func", &self.func())
            .field("i2cmode", &self.i2cmode())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio0_5 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio0_5 {{ func: {:?}, i2cmode: {:?} }}",
            self.func(),
            self.i2cmode()
        )
    }
}
#[doc = "I/O configuration for pin PIO0_6/USB_CONNECT/SCK0"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio0_6(pub u32);
impl Pio0_6 {
    #[doc = "Selects pin function. Values 0x3 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio0_6 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio0_6::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x3 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio0_6) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio0_6 {
    #[inline(always)]
    fn default() -> Pio0_6 {
        Pio0_6(0)
    }
}
impl core::fmt::Debug for Pio0_6 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio0_6")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio0_6 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio0_6 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO0_7/CTS"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio0_7(pub u32);
impl Pio0_7 {
    #[doc = "Selects pin function. Values 0x2 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio0_7 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio0_7::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x2 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio0_7) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio0_7 {
    #[inline(always)]
    fn default() -> Pio0_7 {
        Pio0_7(0)
    }
}
impl core::fmt::Debug for Pio0_7 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio0_7")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio0_7 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio0_7 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO0_8/MISO0/CT16B0_MAT0"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio0_8(pub u32);
impl Pio0_8 {
    #[doc = "Selects pin function. Values 0x3 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio0_8 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio0_8::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x3 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio0_8) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio0_8 {
    #[inline(always)]
    fn default() -> Pio0_8 {
        Pio0_8(0)
    }
}
impl core::fmt::Debug for Pio0_8 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio0_8")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio0_8 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio0_8 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO0_9/MOSI0/CT16B0_MAT1"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio0_9(pub u32);
impl Pio0_9 {
    #[doc = "Selects pin function. Values 0x3 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio0_9 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio0_9::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x3 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio0_9) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio0_9 {
    #[inline(always)]
    fn default() -> Pio0_9 {
        Pio0_9(0)
    }
}
impl core::fmt::Debug for Pio0_9 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio0_9")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio0_9 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio0_9 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO1_0/CT32B1_MAT0"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio1_0(pub u32);
impl Pio1_0 {
    #[doc = "Selects pin function. Values 0x2 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio1_0 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio1_0::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x2 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio1_0) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio1_0 {
    #[inline(always)]
    fn default() -> Pio1_0 {
        Pio1_0(0)
    }
}
impl core::fmt::Debug for Pio1_0 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio1_0")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio1_0 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio1_0 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO1_1/CT32B1_MAT1"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio1_1(pub u32);
impl Pio1_1 {
    #[doc = "Selects pin function. Values 0x2 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio1_1 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio1_1::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x2 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio1_1) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio1_1 {
    #[inline(always)]
    fn default() -> Pio1_1 {
        Pio1_1(0)
    }
}
impl core::fmt::Debug for Pio1_1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio1_1")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio1_1 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio1_1 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO1_10"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio1_10(pub u32);
impl Pio1_10 {
    #[doc = "Selects pin function. Values 0x1 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio1_10 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio1_10::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x1 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio1_10) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio1_10 {
    #[inline(always)]
    fn default() -> Pio1_10 {
        Pio1_10(0)
    }
}
impl core::fmt::Debug for Pio1_10 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio1_10")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio1_10 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio1_10 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO1_11"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio1_11(pub u32);
impl Pio1_11 {
    #[doc = "Selects pin function. Values 0x1 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio1_11 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio1_11::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x1 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio1_11) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio1_11 {
    #[inline(always)]
    fn default() -> Pio1_11 {
        Pio1_11(0)
    }
}
impl core::fmt::Debug for Pio1_11 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio1_11")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio1_11 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio1_11 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO1_12"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio1_12(pub u32);
impl Pio1_12 {
    #[doc = "Selects pin function. Values 0x1 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio1_12 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio1_12::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x1 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio1_12) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio1_12 {
    #[inline(always)]
    fn default() -> Pio1_12 {
        Pio1_12(0)
    }
}
impl core::fmt::Debug for Pio1_12 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio1_12")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio1_12 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio1_12 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO1_13/DTR/CT16B0_MAT0/TXD"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio1_13(pub u32);
impl Pio1_13 {
    #[doc = "Selects pin function. Values 0x4 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio1_13 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio1_13::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x4 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio1_13) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio1_13 {
    #[inline(always)]
    fn default() -> Pio1_13 {
        Pio1_13(0)
    }
}
impl core::fmt::Debug for Pio1_13 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio1_13")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio1_13 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio1_13 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO1_14/DSR/CT16B0_MAT1/RXD"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio1_14(pub u32);
impl Pio1_14 {
    #[doc = "Selects pin function. Values 0x4 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio1_14 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio1_14::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x4 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio1_14) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio1_14 {
    #[inline(always)]
    fn default() -> Pio1_14 {
        Pio1_14(0)
    }
}
impl core::fmt::Debug for Pio1_14 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio1_14")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio1_14 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio1_14 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO1_15/DCD/ CT16B0_MAT2/SCK1"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio1_15(pub u32);
impl Pio1_15 {
    #[doc = "Selects pin function. Values 0x4 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio1_15 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio1_15::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x4 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio1_15) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio1_15 {
    #[inline(always)]
    fn default() -> Pio1_15 {
        Pio1_15(0)
    }
}
impl core::fmt::Debug for Pio1_15 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio1_15")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio1_15 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio1_15 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO1_16/RI/CT16B0_CAP0"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio1_16(pub u32);
impl Pio1_16 {
    #[doc = "Selects pin function. Values 0x3 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio1_16 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio1_16::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x3 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio1_16) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio1_16 {
    #[inline(always)]
    fn default() -> Pio1_16 {
        Pio1_16(0)
    }
}
impl core::fmt::Debug for Pio1_16 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio1_16")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio1_16 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio1_16 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for PIO1_17/CT16B0_CAP1/RXD"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio1_17(pub u32);
impl Pio1_17 {
    #[doc = "Selects pin function. Values 0x3 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio1_17 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio1_17::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x3 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio1_17) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio1_17 {
    #[inline(always)]
    fn default() -> Pio1_17 {
        Pio1_17(0)
    }
}
impl core::fmt::Debug for Pio1_17 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio1_17")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio1_17 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio1_17 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for PIO1_18/CT16B1_CAP1/TXD"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio1_18(pub u32);
impl Pio1_18 {
    #[doc = "Selects pin function. Values 0x3 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio1_18 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio1_18::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x3 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio1_18) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio1_18 {
    #[inline(always)]
    fn default() -> Pio1_18 {
        Pio1_18(0)
    }
}
impl core::fmt::Debug for Pio1_18 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio1_18")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio1_18 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio1_18 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO1_19/DTR/SSEL1"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio1_19(pub u32);
impl Pio1_19 {
    #[doc = "Selects pin function. Values 0x3 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio1_19 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio1_19::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x3 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio1_19) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio1_19 {
    #[inline(always)]
    fn default() -> Pio1_19 {
        Pio1_19(0)
    }
}
impl core::fmt::Debug for Pio1_19 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio1_19")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio1_19 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio1_19 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO1_2/CT32B1_MAT2"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio1_2(pub u32);
impl Pio1_2 {
    #[doc = "Selects pin function. Values 0x2 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio1_2 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio1_2::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x2 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio1_2) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio1_2 {
    #[inline(always)]
    fn default() -> Pio1_2 {
        Pio1_2(0)
    }
}
impl core::fmt::Debug for Pio1_2 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio1_2")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio1_2 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio1_2 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO1_20/DSR/SCK1"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio1_20(pub u32);
impl Pio1_20 {
    #[doc = "Selects pin function. Values 0x3 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio1_20 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio1_20::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x3 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio1_20) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio1_20 {
    #[inline(always)]
    fn default() -> Pio1_20 {
        Pio1_20(0)
    }
}
impl core::fmt::Debug for Pio1_20 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio1_20")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio1_20 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio1_20 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO1_21/DCD/MISO1"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio1_21(pub u32);
impl Pio1_21 {
    #[doc = "Selects pin function. Values 0x3 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio1_21 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio1_21::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x3 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio1_21) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio1_21 {
    #[inline(always)]
    fn default() -> Pio1_21 {
        Pio1_21(0)
    }
}
impl core::fmt::Debug for Pio1_21 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio1_21")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio1_21 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio1_21 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO1_22/RI/MOSI1"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio1_22(pub u32);
impl Pio1_22 {
    #[doc = "Selects pin function. Values 0x3 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio1_22 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio1_22::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x3 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio1_22) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio1_22 {
    #[inline(always)]
    fn default() -> Pio1_22 {
        Pio1_22(0)
    }
}
impl core::fmt::Debug for Pio1_22 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio1_22")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio1_22 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio1_22 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO1_23/CT16B1_MAT1/SSEL1"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio1_23(pub u32);
impl Pio1_23 {
    #[doc = "Selects pin function. Values 0x3 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio1_23 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio1_23::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x3 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio1_23) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio1_23 {
    #[inline(always)]
    fn default() -> Pio1_23 {
        Pio1_23(0)
    }
}
impl core::fmt::Debug for Pio1_23 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio1_23")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio1_23 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio1_23 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO1_24/ CT32B0_MAT0"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio1_24(pub u32);
impl Pio1_24 {
    #[doc = "Selects pin function. Values 0x2 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio1_24 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio1_24::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x2 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio1_24) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio1_24 {
    #[inline(always)]
    fn default() -> Pio1_24 {
        Pio1_24(0)
    }
}
impl core::fmt::Debug for Pio1_24 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio1_24")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio1_24 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio1_24 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO1_25/CT32B0_MAT1"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio1_25(pub u32);
impl Pio1_25 {
    #[doc = "Selects pin function. Values 0x2 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio1_25 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio1_25::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x2 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio1_25) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio1_25 {
    #[inline(always)]
    fn default() -> Pio1_25 {
        Pio1_25(0)
    }
}
impl core::fmt::Debug for Pio1_25 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio1_25")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio1_25 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio1_25 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO1_26/CT32B0_MAT2/ RXD"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio1_26(pub u32);
impl Pio1_26 {
    #[doc = "Selects pin function. Values 0x3 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio1_26 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio1_26::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x3 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio1_26) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio1_26 {
    #[inline(always)]
    fn default() -> Pio1_26 {
        Pio1_26(0)
    }
}
impl core::fmt::Debug for Pio1_26 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio1_26")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio1_26 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio1_26 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO1_27/CT32B0_MAT3/ TXD"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio1_27(pub u32);
impl Pio1_27 {
    #[doc = "Selects pin function. Values 0x3 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio1_27 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio1_27::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x3 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio1_27) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio1_27 {
    #[inline(always)]
    fn default() -> Pio1_27 {
        Pio1_27(0)
    }
}
impl core::fmt::Debug for Pio1_27 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio1_27")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio1_27 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio1_27 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO1_28/CT32B0_CAP0/ SCLK"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio1_28(pub u32);
impl Pio1_28 {
    #[doc = "Selects pin function. Values 0x3 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio1_28 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio1_28::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x3 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio1_28) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio1_28 {
    #[inline(always)]
    fn default() -> Pio1_28 {
        Pio1_28(0)
    }
}
impl core::fmt::Debug for Pio1_28 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio1_28")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio1_28 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio1_28 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO1_29/SCK0/ CT32B0_CAP1"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio1_29(pub u32);
impl Pio1_29 {
    #[doc = "Selects pin function. Values 0x3 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio1_29 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio1_29::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x3 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio1_29) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio1_29 {
    #[inline(always)]
    fn default() -> Pio1_29 {
        Pio1_29(0)
    }
}
impl core::fmt::Debug for Pio1_29 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio1_29")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio1_29 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio1_29 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO1_3/CT32B1_MAT3"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio1_3(pub u32);
impl Pio1_3 {
    #[doc = "Selects pin function. Values 0x2 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio1_3 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio1_3::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x2 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio1_3) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio1_3 {
    #[inline(always)]
    fn default() -> Pio1_3 {
        Pio1_3(0)
    }
}
impl core::fmt::Debug for Pio1_3 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio1_3")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio1_3 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio1_3 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO1_31"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio1_31(pub u32);
impl Pio1_31 {
    #[doc = "Selects pin function. Values 0x1 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio1_31 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio1_31::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x1 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio1_31) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio1_31 {
    #[inline(always)]
    fn default() -> Pio1_31 {
        Pio1_31(0)
    }
}
impl core::fmt::Debug for Pio1_31 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio1_31")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio1_31 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio1_31 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO1_4/CT32B1_CAP0"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio1_4(pub u32);
impl Pio1_4 {
    #[doc = "Selects pin function. Values 0x2 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio1_4 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio1_4::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x2 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio1_4) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio1_4 {
    #[inline(always)]
    fn default() -> Pio1_4 {
        Pio1_4(0)
    }
}
impl core::fmt::Debug for Pio1_4 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio1_4")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio1_4 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio1_4 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO1_5/CT32B1_CAP1"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio1_5(pub u32);
impl Pio1_5 {
    #[doc = "Selects pin function. Values 0x2 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio1_5 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio1_5::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x2 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio1_5) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio1_5 {
    #[inline(always)]
    fn default() -> Pio1_5 {
        Pio1_5(0)
    }
}
impl core::fmt::Debug for Pio1_5 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio1_5")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio1_5 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio1_5 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO1_6"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio1_6(pub u32);
impl Pio1_6 {
    #[doc = "Selects pin function. Values 0x2 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio1_6 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio1_6::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x2 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio1_6) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio1_6 {
    #[inline(always)]
    fn default() -> Pio1_6 {
        Pio1_6(0)
    }
}
impl core::fmt::Debug for Pio1_6 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio1_6")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio1_6 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio1_6 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO1_7"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio1_7(pub u32);
impl Pio1_7 {
    #[doc = "Selects pin function. Values 0x2 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio1_7 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio1_7::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x2 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio1_7) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio1_7 {
    #[inline(always)]
    fn default() -> Pio1_7 {
        Pio1_7(0)
    }
}
impl core::fmt::Debug for Pio1_7 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio1_7")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio1_7 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio1_7 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO1_8"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio1_8(pub u32);
impl Pio1_8 {
    #[doc = "Selects pin function. Values 0x1 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio1_8 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio1_8::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x1 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio1_8) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio1_8 {
    #[inline(always)]
    fn default() -> Pio1_8 {
        Pio1_8(0)
    }
}
impl core::fmt::Debug for Pio1_8 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio1_8")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio1_8 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio1_8 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}
#[doc = "I/O configuration for pin PIO1_9"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pio1_9(pub u32);
impl Pio1_9 {
    #[doc = "Selects pin function. Values 0x1 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn func(&self) -> super::vals::FuncPio1_9 {
        let val = (self.0 >> 0usize) & 0x07;
        super::vals::FuncPio1_9::from_bits(val as u8)
    }
    #[doc = "Selects pin function. Values 0x1 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_func(&mut self, val: super::vals::FuncPio1_9) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 3usize) & 0x03;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Selects function mode (on-chip pull-up/pull-down resistor control)."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
    }
    #[doc = "Hysteresis."]
    #[must_use]
    #[inline(always)]
    pub const fn hys(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Hysteresis."]
    #[inline(always)]
    pub const fn set_hys(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Invert input"]
    #[must_use]
    #[inline(always)]
    pub const fn inv(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Invert input"]
    #[inline(always)]
    pub const fn set_inv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Open-drain mode."]
    #[must_use]
    #[inline(always)]
    pub const fn od(&self) -> super::vals::Od {
        let val = (self.0 >> 10usize) & 0x01;
        super::vals::Od::from_bits(val as u8)
    }
    #[doc = "Open-drain mode."]
    #[inline(always)]
    pub const fn set_od(&mut self, val: super::vals::Od) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
    }
}
impl Default for Pio1_9 {
    #[inline(always)]
    fn default() -> Pio1_9 {
        Pio1_9(0)
    }
}
impl core::fmt::Debug for Pio1_9 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pio1_9")
            .field("func", &self.func())
            .field("mode", &self.mode())
            .field("hys", &self.hys())
            .field("inv", &self.inv())
            .field("od", &self.od())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pio1_9 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pio1_9 {{ func: {:?}, mode: {:?}, hys: {=bool:?}, inv: {=bool:?}, od: {:?} }}",
            self.func(),
            self.mode(),
            self.hys(),
            self.inv(),
            self.od()
        )
    }
}

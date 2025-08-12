#[doc = "Auto-baud Control Register. Contains controls for the auto-baud feature."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Acr(pub u32);
impl Acr {
    #[doc = "This bit is automatically cleared after auto-baud completion."]
    #[must_use]
    #[inline(always)]
    pub const fn start(&self) -> super::vals::Start {
        let val = (self.0 >> 0usize) & 0x01;
        super::vals::Start::from_bits(val as u8)
    }
    #[doc = "This bit is automatically cleared after auto-baud completion."]
    #[inline(always)]
    pub const fn set_start(&mut self, val: super::vals::Start) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
    }
    #[doc = "Auto-baud mode select bit."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::Mode {
        let val = (self.0 >> 1usize) & 0x01;
        super::vals::Mode::from_bits(val as u8)
    }
    #[doc = "Auto-baud mode select bit."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::Mode) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val.to_bits() as u32) & 0x01) << 1usize);
    }
    #[doc = "Start mode"]
    #[must_use]
    #[inline(always)]
    pub const fn autorestart(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Start mode"]
    #[inline(always)]
    pub const fn set_autorestart(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "End of auto-baud interrupt clear bit (write only accessible)."]
    #[must_use]
    #[inline(always)]
    pub const fn abeointclr(&self) -> super::vals::Intclr {
        let val = (self.0 >> 8usize) & 0x01;
        super::vals::Intclr::from_bits(val as u8)
    }
    #[doc = "End of auto-baud interrupt clear bit (write only accessible)."]
    #[inline(always)]
    pub const fn set_abeointclr(&mut self, val: super::vals::Intclr) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
    }
    #[doc = "Auto-baud time-out interrupt clear bit (write only accessible)."]
    #[must_use]
    #[inline(always)]
    pub const fn abtointclr(&self) -> super::vals::Intclr {
        let val = (self.0 >> 9usize) & 0x01;
        super::vals::Intclr::from_bits(val as u8)
    }
    #[doc = "Auto-baud time-out interrupt clear bit (write only accessible)."]
    #[inline(always)]
    pub const fn set_abtointclr(&mut self, val: super::vals::Intclr) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
    }
}
impl Default for Acr {
    #[inline(always)]
    fn default() -> Acr {
        Acr(0)
    }
}
impl core::fmt::Debug for Acr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Acr")
            .field("start", &self.start())
            .field("mode", &self.mode())
            .field("autorestart", &self.autorestart())
            .field("abeointclr", &self.abeointclr())
            .field("abtointclr", &self.abtointclr())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Acr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Acr {{ start: {:?}, mode: {:?}, autorestart: {=bool:?}, abeointclr: {:?}, abtointclr: {:?} }}",
            self.start(),
            self.mode(),
            self.autorestart(),
            self.abeointclr(),
            self.abtointclr()
        )
    }
}
#[doc = "Divisor Latch LSB. Least significant byte of the baud rate divisor value. The full divisor is used to generate a baud rate from the fractional rate divider. (DLAB=1)"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dll(pub u32);
impl Dll {
    #[doc = "The USART Divisor Latch LSB Register, along with the DLM register, determines the baud rate of the USART."]
    #[must_use]
    #[inline(always)]
    pub const fn dllsb(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "The USART Divisor Latch LSB Register, along with the DLM register, determines the baud rate of the USART."]
    #[inline(always)]
    pub const fn set_dllsb(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
}
impl Default for Dll {
    #[inline(always)]
    fn default() -> Dll {
        Dll(0)
    }
}
impl core::fmt::Debug for Dll {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Dll").field("dllsb", &self.dllsb()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Dll {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Dll {{ dllsb: {=u8:?} }}", self.dllsb())
    }
}
#[doc = "Divisor Latch MSB. Most significant byte of the baud rate divisor value. The full divisor is used to generate a baud rate from the fractional rate divider. (DLAB=1)"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dlm(pub u32);
impl Dlm {
    #[doc = "The USART Divisor Latch MSB Register, along with the DLL register, determines the baud rate of the USART."]
    #[must_use]
    #[inline(always)]
    pub const fn dlmsb(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "The USART Divisor Latch MSB Register, along with the DLL register, determines the baud rate of the USART."]
    #[inline(always)]
    pub const fn set_dlmsb(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
}
impl Default for Dlm {
    #[inline(always)]
    fn default() -> Dlm {
        Dlm(0)
    }
}
impl core::fmt::Debug for Dlm {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Dlm").field("dlmsb", &self.dlmsb()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Dlm {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Dlm {{ dlmsb: {=u8:?} }}", self.dlmsb())
    }
}
#[doc = "FIFO Control Register. Controls USART FIFO usage and modes."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fcr(pub u32);
impl Fcr {
    #[doc = "FIFO enable"]
    #[must_use]
    #[inline(always)]
    pub const fn fifoen(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "FIFO enable"]
    #[inline(always)]
    pub const fn set_fifoen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "RX FIFO Reset"]
    #[must_use]
    #[inline(always)]
    pub const fn rxfifores(&self) -> super::vals::Rxfifores {
        let val = (self.0 >> 1usize) & 0x01;
        super::vals::Rxfifores::from_bits(val as u8)
    }
    #[doc = "RX FIFO Reset"]
    #[inline(always)]
    pub const fn set_rxfifores(&mut self, val: super::vals::Rxfifores) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val.to_bits() as u32) & 0x01) << 1usize);
    }
    #[doc = "TX FIFO Reset"]
    #[must_use]
    #[inline(always)]
    pub const fn txfifores(&self) -> super::vals::Txfifores {
        let val = (self.0 >> 2usize) & 0x01;
        super::vals::Txfifores::from_bits(val as u8)
    }
    #[doc = "TX FIFO Reset"]
    #[inline(always)]
    pub const fn set_txfifores(&mut self, val: super::vals::Txfifores) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val.to_bits() as u32) & 0x01) << 2usize);
    }
    #[doc = "RX Trigger Level. These two bits determine how many receiver USART FIFO characters must be written before an interrupt is activated."]
    #[must_use]
    #[inline(always)]
    pub const fn rxtl(&self) -> super::vals::Rxtl {
        let val = (self.0 >> 6usize) & 0x03;
        super::vals::Rxtl::from_bits(val as u8)
    }
    #[doc = "RX Trigger Level. These two bits determine how many receiver USART FIFO characters must be written before an interrupt is activated."]
    #[inline(always)]
    pub const fn set_rxtl(&mut self, val: super::vals::Rxtl) {
        self.0 = (self.0 & !(0x03 << 6usize)) | (((val.to_bits() as u32) & 0x03) << 6usize);
    }
}
impl Default for Fcr {
    #[inline(always)]
    fn default() -> Fcr {
        Fcr(0)
    }
}
impl core::fmt::Debug for Fcr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Fcr")
            .field("fifoen", &self.fifoen())
            .field("rxfifores", &self.rxfifores())
            .field("txfifores", &self.txfifores())
            .field("rxtl", &self.rxtl())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Fcr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Fcr {{ fifoen: {=bool:?}, rxfifores: {:?}, txfifores: {:?}, rxtl: {:?} }}",
            self.fifoen(),
            self.rxfifores(),
            self.txfifores(),
            self.rxtl()
        )
    }
}
#[doc = "Fractional Divider Register. Generates a clock input for the baud rate divider."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fdr(pub u32);
impl Fdr {
    #[doc = "Baud rate generation pre-scaler divisor value. If this field is 0, fractional baud rate generator will not impact the USART baud rate."]
    #[must_use]
    #[inline(always)]
    pub const fn divaddval(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Baud rate generation pre-scaler divisor value. If this field is 0, fractional baud rate generator will not impact the USART baud rate."]
    #[inline(always)]
    pub const fn set_divaddval(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
    #[doc = "Baud rate pre-scaler multiplier value. This field must be greater or equal 1 for USART to operate properly, regardless of whether the fractional baud rate generator is used or not."]
    #[must_use]
    #[inline(always)]
    pub const fn mulval(&self) -> u8 {
        let val = (self.0 >> 4usize) & 0x0f;
        val as u8
    }
    #[doc = "Baud rate pre-scaler multiplier value. This field must be greater or equal 1 for USART to operate properly, regardless of whether the fractional baud rate generator is used or not."]
    #[inline(always)]
    pub const fn set_mulval(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
    }
}
impl Default for Fdr {
    #[inline(always)]
    fn default() -> Fdr {
        Fdr(0)
    }
}
impl core::fmt::Debug for Fdr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Fdr")
            .field("divaddval", &self.divaddval())
            .field("mulval", &self.mulval())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Fdr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Fdr {{ divaddval: {=u8:?}, mulval: {=u8:?} }}",
            self.divaddval(),
            self.mulval()
        )
    }
}
#[doc = "Half duplex enable register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Hden(pub u32);
impl Hden {
    #[doc = "Half-duplex mode enable"]
    #[must_use]
    #[inline(always)]
    pub const fn hden(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Half-duplex mode enable"]
    #[inline(always)]
    pub const fn set_hden(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
}
impl Default for Hden {
    #[inline(always)]
    fn default() -> Hden {
        Hden(0)
    }
}
impl core::fmt::Debug for Hden {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Hden").field("hden", &self.hden()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Hden {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Hden {{ hden: {=bool:?} }}", self.hden())
    }
}
#[doc = "IrDA Control Register. Enables and configures the IrDA (remote control) mode."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Icr(pub u32);
impl Icr {
    #[doc = "IrDA mode enable"]
    #[must_use]
    #[inline(always)]
    pub const fn irdaen(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "IrDA mode enable"]
    #[inline(always)]
    pub const fn set_irdaen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Serial input inverter"]
    #[must_use]
    #[inline(always)]
    pub const fn irdainv(&self) -> super::vals::Irdainv {
        let val = (self.0 >> 1usize) & 0x01;
        super::vals::Irdainv::from_bits(val as u8)
    }
    #[doc = "Serial input inverter"]
    #[inline(always)]
    pub const fn set_irdainv(&mut self, val: super::vals::Irdainv) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val.to_bits() as u32) & 0x01) << 1usize);
    }
    #[doc = "IrDA fixed pulse width mode."]
    #[must_use]
    #[inline(always)]
    pub const fn fixpulseen(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "IrDA fixed pulse width mode."]
    #[inline(always)]
    pub const fn set_fixpulseen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Configures the pulse width when FixPulseEn = 1."]
    #[must_use]
    #[inline(always)]
    pub const fn pulsediv(&self) -> super::vals::Pulsediv {
        let val = (self.0 >> 3usize) & 0x07;
        super::vals::Pulsediv::from_bits(val as u8)
    }
    #[doc = "Configures the pulse width when FixPulseEn = 1."]
    #[inline(always)]
    pub const fn set_pulsediv(&mut self, val: super::vals::Pulsediv) {
        self.0 = (self.0 & !(0x07 << 3usize)) | (((val.to_bits() as u32) & 0x07) << 3usize);
    }
}
impl Default for Icr {
    #[inline(always)]
    fn default() -> Icr {
        Icr(0)
    }
}
impl core::fmt::Debug for Icr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Icr")
            .field("irdaen", &self.irdaen())
            .field("irdainv", &self.irdainv())
            .field("fixpulseen", &self.fixpulseen())
            .field("pulsediv", &self.pulsediv())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Icr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Icr {{ irdaen: {=bool:?}, irdainv: {:?}, fixpulseen: {=bool:?}, pulsediv: {:?} }}",
            self.irdaen(),
            self.irdainv(),
            self.fixpulseen(),
            self.pulsediv()
        )
    }
}
#[doc = "Interrupt Enable Register. Contains individual interrupt enable bits for the 7 potential USART interrupts. (DLAB=0)"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ier(pub u32);
impl Ier {
    #[doc = "RBR Interrupt Enable. Enables the Receive Data Available interrupt. It also controls the Character Receive Time-out interrupt."]
    #[must_use]
    #[inline(always)]
    pub const fn rbrinten(&self) -> super::vals::Rbrinten {
        let val = (self.0 >> 0usize) & 0x01;
        super::vals::Rbrinten::from_bits(val as u8)
    }
    #[doc = "RBR Interrupt Enable. Enables the Receive Data Available interrupt. It also controls the Character Receive Time-out interrupt."]
    #[inline(always)]
    pub const fn set_rbrinten(&mut self, val: super::vals::Rbrinten) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
    }
    #[doc = "THRE Interrupt Enable. Enables the THRE interrupt. The status of this interrupt can be read from LSR\\[5\\]."]
    #[must_use]
    #[inline(always)]
    pub const fn threinten(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "THRE Interrupt Enable. Enables the THRE interrupt. The status of this interrupt can be read from LSR\\[5\\]."]
    #[inline(always)]
    pub const fn set_threinten(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Enables the Receive Line Status interrupt. The status of this interrupt can be read from LSR\\[4:1\\]."]
    #[must_use]
    #[inline(always)]
    pub const fn rlsinten(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the Receive Line Status interrupt. The status of this interrupt can be read from LSR\\[4:1\\]."]
    #[inline(always)]
    pub const fn set_rlsinten(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Enables the Modem Status interrupt. The components of this interrupt can be read from the MSR."]
    #[must_use]
    #[inline(always)]
    pub const fn msinten(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the Modem Status interrupt. The components of this interrupt can be read from the MSR."]
    #[inline(always)]
    pub const fn set_msinten(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Enables the end of auto-baud interrupt."]
    #[must_use]
    #[inline(always)]
    pub const fn abeointen(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the end of auto-baud interrupt."]
    #[inline(always)]
    pub const fn set_abeointen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Enables the auto-baud time-out interrupt."]
    #[must_use]
    #[inline(always)]
    pub const fn abtointen(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Enables the auto-baud time-out interrupt."]
    #[inline(always)]
    pub const fn set_abtointen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
}
impl Default for Ier {
    #[inline(always)]
    fn default() -> Ier {
        Ier(0)
    }
}
impl core::fmt::Debug for Ier {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ier")
            .field("rbrinten", &self.rbrinten())
            .field("threinten", &self.threinten())
            .field("rlsinten", &self.rlsinten())
            .field("msinten", &self.msinten())
            .field("abeointen", &self.abeointen())
            .field("abtointen", &self.abtointen())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ier {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ier {{ rbrinten: {:?}, threinten: {=bool:?}, rlsinten: {=bool:?}, msinten: {=bool:?}, abeointen: {=bool:?}, abtointen: {=bool:?} }}",
            self.rbrinten(),
            self.threinten(),
            self.rlsinten(),
            self.msinten(),
            self.abeointen(),
            self.abtointen()
        )
    }
}
#[doc = "Interrupt ID Register. Identifies which interrupt(s) are pending."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Iir(pub u32);
impl Iir {
    #[doc = "Interrupt status. Note that IIR\\[0\\] is active low. The pending interrupt can be determined by evaluating IIR\\[3:1\\]."]
    #[must_use]
    #[inline(always)]
    pub const fn intstatus(&self) -> super::vals::Intstatus {
        let val = (self.0 >> 0usize) & 0x01;
        super::vals::Intstatus::from_bits(val as u8)
    }
    #[doc = "Interrupt status. Note that IIR\\[0\\] is active low. The pending interrupt can be determined by evaluating IIR\\[3:1\\]."]
    #[inline(always)]
    pub const fn set_intstatus(&mut self, val: super::vals::Intstatus) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
    }
    #[doc = "Interrupt identification. IER\\[3:1\\] identifies an interrupt corresponding to the USART Rx FIFO. All other values of IER\\[3:1\\] not listed below are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn intid(&self) -> super::vals::Intid {
        let val = (self.0 >> 1usize) & 0x07;
        super::vals::Intid::from_bits(val as u8)
    }
    #[doc = "Interrupt identification. IER\\[3:1\\] identifies an interrupt corresponding to the USART Rx FIFO. All other values of IER\\[3:1\\] not listed below are reserved."]
    #[inline(always)]
    pub const fn set_intid(&mut self, val: super::vals::Intid) {
        self.0 = (self.0 & !(0x07 << 1usize)) | (((val.to_bits() as u32) & 0x07) << 1usize);
    }
    #[doc = "These bits are equivalent to FCR\\[0\\]."]
    #[must_use]
    #[inline(always)]
    pub const fn fifoen(&self) -> u8 {
        let val = (self.0 >> 6usize) & 0x03;
        val as u8
    }
    #[doc = "These bits are equivalent to FCR\\[0\\]."]
    #[inline(always)]
    pub const fn set_fifoen(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 6usize)) | (((val as u32) & 0x03) << 6usize);
    }
    #[doc = "End of auto-baud interrupt. True if auto-baud has finished successfully and interrupt is enabled."]
    #[must_use]
    #[inline(always)]
    pub const fn abeoint(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "End of auto-baud interrupt. True if auto-baud has finished successfully and interrupt is enabled."]
    #[inline(always)]
    pub const fn set_abeoint(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Auto-baud time-out interrupt. True if auto-baud has timed out and interrupt is enabled."]
    #[must_use]
    #[inline(always)]
    pub const fn abtoint(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Auto-baud time-out interrupt. True if auto-baud has timed out and interrupt is enabled."]
    #[inline(always)]
    pub const fn set_abtoint(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
}
impl Default for Iir {
    #[inline(always)]
    fn default() -> Iir {
        Iir(0)
    }
}
impl core::fmt::Debug for Iir {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Iir")
            .field("intstatus", &self.intstatus())
            .field("intid", &self.intid())
            .field("fifoen", &self.fifoen())
            .field("abeoint", &self.abeoint())
            .field("abtoint", &self.abtoint())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Iir {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Iir {{ intstatus: {:?}, intid: {:?}, fifoen: {=u8:?}, abeoint: {=bool:?}, abtoint: {=bool:?} }}",
            self.intstatus(),
            self.intid(),
            self.fifoen(),
            self.abeoint(),
            self.abtoint()
        )
    }
}
#[doc = "Line Control Register. Contains controls for frame formatting and break generation."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Lcr(pub u32);
impl Lcr {
    #[doc = "Word Length Select"]
    #[must_use]
    #[inline(always)]
    pub const fn wls(&self) -> super::vals::Wls {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::Wls::from_bits(val as u8)
    }
    #[doc = "Word Length Select"]
    #[inline(always)]
    pub const fn set_wls(&mut self, val: super::vals::Wls) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
    }
    #[doc = "Stop Bit Select"]
    #[must_use]
    #[inline(always)]
    pub const fn sbs(&self) -> super::vals::Sbs {
        let val = (self.0 >> 2usize) & 0x01;
        super::vals::Sbs::from_bits(val as u8)
    }
    #[doc = "Stop Bit Select"]
    #[inline(always)]
    pub const fn set_sbs(&mut self, val: super::vals::Sbs) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val.to_bits() as u32) & 0x01) << 2usize);
    }
    #[doc = "Parity Enable"]
    #[must_use]
    #[inline(always)]
    pub const fn pe(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Parity Enable"]
    #[inline(always)]
    pub const fn set_pe(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Parity Select"]
    #[must_use]
    #[inline(always)]
    pub const fn ps(&self) -> super::vals::Ps {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Ps::from_bits(val as u8)
    }
    #[doc = "Parity Select"]
    #[inline(always)]
    pub const fn set_ps(&mut self, val: super::vals::Ps) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Break Control"]
    #[must_use]
    #[inline(always)]
    pub const fn bc(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Break Control"]
    #[inline(always)]
    pub const fn set_bc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Divisor Latch Access Bit"]
    #[must_use]
    #[inline(always)]
    pub const fn dlab(&self) -> super::vals::Dlab {
        let val = (self.0 >> 7usize) & 0x01;
        super::vals::Dlab::from_bits(val as u8)
    }
    #[doc = "Divisor Latch Access Bit"]
    #[inline(always)]
    pub const fn set_dlab(&mut self, val: super::vals::Dlab) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
    }
}
impl Default for Lcr {
    #[inline(always)]
    fn default() -> Lcr {
        Lcr(0)
    }
}
impl core::fmt::Debug for Lcr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Lcr")
            .field("wls", &self.wls())
            .field("sbs", &self.sbs())
            .field("pe", &self.pe())
            .field("ps", &self.ps())
            .field("bc", &self.bc())
            .field("dlab", &self.dlab())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Lcr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Lcr {{ wls: {:?}, sbs: {:?}, pe: {=bool:?}, ps: {:?}, bc: {=bool:?}, dlab: {:?} }}",
            self.wls(),
            self.sbs(),
            self.pe(),
            self.ps(),
            self.bc(),
            self.dlab()
        )
    }
}
#[doc = "Line Status Register. Contains flags for transmit and receive status, including line errors."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Lsr(pub u32);
impl Lsr {
    #[doc = "Receiver Data Ready:LSR\\[0\\] is set when the RBR holds an unread character and is cleared when the USART RBR FIFO is empty."]
    #[must_use]
    #[inline(always)]
    pub const fn rdr(&self) -> super::vals::Rdr {
        let val = (self.0 >> 0usize) & 0x01;
        super::vals::Rdr::from_bits(val as u8)
    }
    #[doc = "Receiver Data Ready:LSR\\[0\\] is set when the RBR holds an unread character and is cleared when the USART RBR FIFO is empty."]
    #[inline(always)]
    pub const fn set_rdr(&mut self, val: super::vals::Rdr) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
    }
    #[doc = "Overrun Error. The overrun error condition is set as soon as it occurs. A LSR read clears LSR\\[1\\]. LSR\\[1\\] is set when USART RSR has a new character assembled and the USART RBR FIFO is full. In this case, the USART RBR FIFO will not be overwritten and the character in the USART RSR will be lost."]
    #[must_use]
    #[inline(always)]
    pub const fn oe(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Overrun Error. The overrun error condition is set as soon as it occurs. A LSR read clears LSR\\[1\\]. LSR\\[1\\] is set when USART RSR has a new character assembled and the USART RBR FIFO is full. In this case, the USART RBR FIFO will not be overwritten and the character in the USART RSR will be lost."]
    #[inline(always)]
    pub const fn set_oe(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Parity Error. When the parity bit of a received character is in the wrong state, a parity error occurs. A LSR read clears LSR\\[2\\]. Time of parity error detection is dependent on FCR\\[0\\]. Note: A parity error is associated with the character at the top of the USART RBR FIFO."]
    #[must_use]
    #[inline(always)]
    pub const fn pe(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Parity Error. When the parity bit of a received character is in the wrong state, a parity error occurs. A LSR read clears LSR\\[2\\]. Time of parity error detection is dependent on FCR\\[0\\]. Note: A parity error is associated with the character at the top of the USART RBR FIFO."]
    #[inline(always)]
    pub const fn set_pe(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Framing Error. When the stop bit of a received character is a logic 0, a framing error occurs. A LSR read clears LSR\\[3\\]. The time of the framing error detection is dependent on FCR0. Upon detection of a framing error, the RX will attempt to re-synchronize to the data and assume that the bad stop bit is actually an early start bit. However, it cannot be assumed that the next received byte will be correct even if there is no Framing Error. Note: A framing error is associated with the character at the top of the USART RBR FIFO."]
    #[must_use]
    #[inline(always)]
    pub const fn fe(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Framing Error. When the stop bit of a received character is a logic 0, a framing error occurs. A LSR read clears LSR\\[3\\]. The time of the framing error detection is dependent on FCR0. Upon detection of a framing error, the RX will attempt to re-synchronize to the data and assume that the bad stop bit is actually an early start bit. However, it cannot be assumed that the next received byte will be correct even if there is no Framing Error. Note: A framing error is associated with the character at the top of the USART RBR FIFO."]
    #[inline(always)]
    pub const fn set_fe(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Break Interrupt. When RXD1 is held in the spacing state (all zeros) for one full character transmission (start, data, parity, stop), a break interrupt occurs. Once the break condition has been detected, the receiver goes idle until RXD1 goes to marking state (all ones). A LSR read clears this status bit. The time of break detection is dependent on FCR\\[0\\]. Note: The break interrupt is associated with the character at the top of the USART RBR FIFO."]
    #[must_use]
    #[inline(always)]
    pub const fn bi(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Break Interrupt. When RXD1 is held in the spacing state (all zeros) for one full character transmission (start, data, parity, stop), a break interrupt occurs. Once the break condition has been detected, the receiver goes idle until RXD1 goes to marking state (all ones). A LSR read clears this status bit. The time of break detection is dependent on FCR\\[0\\]. Note: The break interrupt is associated with the character at the top of the USART RBR FIFO."]
    #[inline(always)]
    pub const fn set_bi(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Transmitter Holding Register Empty. THRE is set immediately upon detection of an empty USART THR and is cleared on a THR write."]
    #[must_use]
    #[inline(always)]
    pub const fn thre(&self) -> super::vals::Thre {
        let val = (self.0 >> 5usize) & 0x01;
        super::vals::Thre::from_bits(val as u8)
    }
    #[doc = "Transmitter Holding Register Empty. THRE is set immediately upon detection of an empty USART THR and is cleared on a THR write."]
    #[inline(always)]
    pub const fn set_thre(&mut self, val: super::vals::Thre) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val.to_bits() as u32) & 0x01) << 5usize);
    }
    #[doc = "Transmitter Empty. TEMT is set when both THR and TSR are empty; TEMT is cleared when either the TSR or the THR contain valid data."]
    #[must_use]
    #[inline(always)]
    pub const fn temt(&self) -> super::vals::Temt {
        let val = (self.0 >> 6usize) & 0x01;
        super::vals::Temt::from_bits(val as u8)
    }
    #[doc = "Transmitter Empty. TEMT is set when both THR and TSR are empty; TEMT is cleared when either the TSR or the THR contain valid data."]
    #[inline(always)]
    pub const fn set_temt(&mut self, val: super::vals::Temt) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val.to_bits() as u32) & 0x01) << 6usize);
    }
    #[doc = "Error in RX FIFO. LSR\\[7\\] is set when a character with a RX error such as framing error, parity error or break interrupt, is loaded into the RBR. This bit is cleared when the LSR register is read and there are no subsequent errors in the USART FIFO."]
    #[must_use]
    #[inline(always)]
    pub const fn rxfe(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Error in RX FIFO. LSR\\[7\\] is set when a character with a RX error such as framing error, parity error or break interrupt, is loaded into the RBR. This bit is cleared when the LSR register is read and there are no subsequent errors in the USART FIFO."]
    #[inline(always)]
    pub const fn set_rxfe(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "Tx Error. In smart card T=0 operation, this bit is set when the smart card has NACKed a transmitted character, one more than the number of times indicated by the TXRETRY field."]
    #[must_use]
    #[inline(always)]
    pub const fn txerr(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Tx Error. In smart card T=0 operation, this bit is set when the smart card has NACKed a transmitted character, one more than the number of times indicated by the TXRETRY field."]
    #[inline(always)]
    pub const fn set_txerr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
}
impl Default for Lsr {
    #[inline(always)]
    fn default() -> Lsr {
        Lsr(0)
    }
}
impl core::fmt::Debug for Lsr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Lsr")
            .field("rdr", &self.rdr())
            .field("oe", &self.oe())
            .field("pe", &self.pe())
            .field("fe", &self.fe())
            .field("bi", &self.bi())
            .field("thre", &self.thre())
            .field("temt", &self.temt())
            .field("rxfe", &self.rxfe())
            .field("txerr", &self.txerr())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Lsr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Lsr {{ rdr: {:?}, oe: {=bool:?}, pe: {=bool:?}, fe: {=bool:?}, bi: {=bool:?}, thre: {:?}, temt: {:?}, rxfe: {=bool:?}, txerr: {=bool:?} }}",
            self.rdr(),
            self.oe(),
            self.pe(),
            self.fe(),
            self.bi(),
            self.thre(),
            self.temt(),
            self.rxfe(),
            self.txerr()
        )
    }
}
#[doc = "Modem Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mcr(pub u32);
impl Mcr {
    #[doc = "Source for modem output pin DTR. This bit reads as 0 when modem loopback mode is active."]
    #[must_use]
    #[inline(always)]
    pub const fn dtrctrl(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Source for modem output pin DTR. This bit reads as 0 when modem loopback mode is active."]
    #[inline(always)]
    pub const fn set_dtrctrl(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Source for modem output pin RTS. This bit reads as 0 when modem loopback mode is active."]
    #[must_use]
    #[inline(always)]
    pub const fn rtsctrl(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Source for modem output pin RTS. This bit reads as 0 when modem loopback mode is active."]
    #[inline(always)]
    pub const fn set_rtsctrl(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Loopback Mode Select. The modem loopback mode provides a mechanism to perform diagnostic loopback testing. Serial data from the transmitter is connected internally to serial input of the receiver. Input pin, RXD, has no effect on loopback and output pin, TXD is held in marking state. The DSR, CTS, DCD, and RI pins are ignored. Externally, DTR and RTS are set inactive. Internally, the upper four bits of the MSR are driven by the lower four bits of the MCR. This permits modem status interrupts to be generated in loopback mode by writing the lower four bits of MCR."]
    #[must_use]
    #[inline(always)]
    pub const fn lms(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Loopback Mode Select. The modem loopback mode provides a mechanism to perform diagnostic loopback testing. Serial data from the transmitter is connected internally to serial input of the receiver. Input pin, RXD, has no effect on loopback and output pin, TXD is held in marking state. The DSR, CTS, DCD, and RI pins are ignored. Externally, DTR and RTS are set inactive. Internally, the upper four bits of the MSR are driven by the lower four bits of the MCR. This permits modem status interrupts to be generated in loopback mode by writing the lower four bits of MCR."]
    #[inline(always)]
    pub const fn set_lms(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "RTS enable"]
    #[must_use]
    #[inline(always)]
    pub const fn rtsen(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "RTS enable"]
    #[inline(always)]
    pub const fn set_rtsen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "CTS enable"]
    #[must_use]
    #[inline(always)]
    pub const fn ctsen(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "CTS enable"]
    #[inline(always)]
    pub const fn set_ctsen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
}
impl Default for Mcr {
    #[inline(always)]
    fn default() -> Mcr {
        Mcr(0)
    }
}
impl core::fmt::Debug for Mcr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Mcr")
            .field("dtrctrl", &self.dtrctrl())
            .field("rtsctrl", &self.rtsctrl())
            .field("lms", &self.lms())
            .field("rtsen", &self.rtsen())
            .field("ctsen", &self.ctsen())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Mcr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Mcr {{ dtrctrl: {=bool:?}, rtsctrl: {=bool:?}, lms: {=bool:?}, rtsen: {=bool:?}, ctsen: {=bool:?} }}",
            self.dtrctrl(),
            self.rtsctrl(),
            self.lms(),
            self.rtsen(),
            self.ctsen()
        )
    }
}
#[doc = "Modem Status Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Msr(pub u32);
impl Msr {
    #[doc = "Delta CTS. Set upon state change of input CTS. Cleared on an MSR read."]
    #[must_use]
    #[inline(always)]
    pub const fn dcts(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Delta CTS. Set upon state change of input CTS. Cleared on an MSR read."]
    #[inline(always)]
    pub const fn set_dcts(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Delta DSR. Set upon state change of input DSR. Cleared on an MSR read."]
    #[must_use]
    #[inline(always)]
    pub const fn ddsr(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Delta DSR. Set upon state change of input DSR. Cleared on an MSR read."]
    #[inline(always)]
    pub const fn set_ddsr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Trailing Edge RI. Set upon low to high transition of input RI. Cleared on an MSR read."]
    #[must_use]
    #[inline(always)]
    pub const fn teri(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Trailing Edge RI. Set upon low to high transition of input RI. Cleared on an MSR read."]
    #[inline(always)]
    pub const fn set_teri(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Delta DCD. Set upon state change of input DCD. Cleared on an MSR read."]
    #[must_use]
    #[inline(always)]
    pub const fn ddcd(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Delta DCD. Set upon state change of input DCD. Cleared on an MSR read."]
    #[inline(always)]
    pub const fn set_ddcd(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Clear To Send State. Complement of input signal CTS. This bit is connected to MCR\\[1\\] in modem loopback mode."]
    #[must_use]
    #[inline(always)]
    pub const fn cts(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Clear To Send State. Complement of input signal CTS. This bit is connected to MCR\\[1\\] in modem loopback mode."]
    #[inline(always)]
    pub const fn set_cts(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Data Set Ready State. Complement of input signal DSR. This bit is connected to MCR\\[0\\] in modem loopback mode."]
    #[must_use]
    #[inline(always)]
    pub const fn dsr(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Data Set Ready State. Complement of input signal DSR. This bit is connected to MCR\\[0\\] in modem loopback mode."]
    #[inline(always)]
    pub const fn set_dsr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Ring Indicator State. Complement of input RI. This bit is connected to MCR\\[2\\] in modem loopback mode."]
    #[must_use]
    #[inline(always)]
    pub const fn ri(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Ring Indicator State. Complement of input RI. This bit is connected to MCR\\[2\\] in modem loopback mode."]
    #[inline(always)]
    pub const fn set_ri(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Data Carrier Detect State. Complement of input DCD. This bit is connected to MCR\\[3\\] in modem loopback mode."]
    #[must_use]
    #[inline(always)]
    pub const fn dcd(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Data Carrier Detect State. Complement of input DCD. This bit is connected to MCR\\[3\\] in modem loopback mode."]
    #[inline(always)]
    pub const fn set_dcd(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
}
impl Default for Msr {
    #[inline(always)]
    fn default() -> Msr {
        Msr(0)
    }
}
impl core::fmt::Debug for Msr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Msr")
            .field("dcts", &self.dcts())
            .field("ddsr", &self.ddsr())
            .field("teri", &self.teri())
            .field("ddcd", &self.ddcd())
            .field("cts", &self.cts())
            .field("dsr", &self.dsr())
            .field("ri", &self.ri())
            .field("dcd", &self.dcd())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Msr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Msr {{ dcts: {=bool:?}, ddsr: {=bool:?}, teri: {=bool:?}, ddcd: {=bool:?}, cts: {=bool:?}, dsr: {=bool:?}, ri: {=bool:?}, dcd: {=bool:?} }}",
            self.dcts(),
            self.ddsr(),
            self.teri(),
            self.ddcd(),
            self.cts(),
            self.dsr(),
            self.ri(),
            self.dcd()
        )
    }
}
#[doc = "Oversampling Register. Controls the degree of oversampling during each bit time."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Osr(pub u32);
impl Osr {
    #[doc = "Fractional part of the oversampling ratio, in units of 1/8th of an input clock period. (001 = 0.125, ..., 111 = 0.875)"]
    #[must_use]
    #[inline(always)]
    pub const fn osfrac(&self) -> u8 {
        let val = (self.0 >> 1usize) & 0x07;
        val as u8
    }
    #[doc = "Fractional part of the oversampling ratio, in units of 1/8th of an input clock period. (001 = 0.125, ..., 111 = 0.875)"]
    #[inline(always)]
    pub const fn set_osfrac(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 1usize)) | (((val as u32) & 0x07) << 1usize);
    }
    #[doc = "Integer part of the oversampling ratio, minus 1. The reset values equate to the normal operating mode of 16 input clocks per bit time."]
    #[must_use]
    #[inline(always)]
    pub const fn osint(&self) -> u8 {
        let val = (self.0 >> 4usize) & 0x0f;
        val as u8
    }
    #[doc = "Integer part of the oversampling ratio, minus 1. The reset values equate to the normal operating mode of 16 input clocks per bit time."]
    #[inline(always)]
    pub const fn set_osint(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
    }
    #[doc = "In Smart Card mode, these bits act as a more-significant extension of the OSint field, allowing an oversampling ratio up to 2048 as required by ISO7816-3. In Smart Card mode, bits 14:4 should initially be set to 371, yielding an oversampling ratio of 372."]
    #[must_use]
    #[inline(always)]
    pub const fn fdint(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0x7f;
        val as u8
    }
    #[doc = "In Smart Card mode, these bits act as a more-significant extension of the OSint field, allowing an oversampling ratio up to 2048 as required by ISO7816-3. In Smart Card mode, bits 14:4 should initially be set to 371, yielding an oversampling ratio of 372."]
    #[inline(always)]
    pub const fn set_fdint(&mut self, val: u8) {
        self.0 = (self.0 & !(0x7f << 8usize)) | (((val as u32) & 0x7f) << 8usize);
    }
}
impl Default for Osr {
    #[inline(always)]
    fn default() -> Osr {
        Osr(0)
    }
}
impl core::fmt::Debug for Osr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Osr")
            .field("osfrac", &self.osfrac())
            .field("osint", &self.osint())
            .field("fdint", &self.fdint())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Osr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Osr {{ osfrac: {=u8:?}, osint: {=u8:?}, fdint: {=u8:?} }}",
            self.osfrac(),
            self.osint(),
            self.fdint()
        )
    }
}
#[doc = "Receiver Buffer Register. Contains the next received character to be read. (DLAB=0)"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rbr(pub u32);
impl Rbr {
    #[doc = "The USART Receiver Buffer Register contains the oldest received byte in the USART RX FIFO."]
    #[must_use]
    #[inline(always)]
    pub const fn rbr(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "The USART Receiver Buffer Register contains the oldest received byte in the USART RX FIFO."]
    #[inline(always)]
    pub const fn set_rbr(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
}
impl Default for Rbr {
    #[inline(always)]
    fn default() -> Rbr {
        Rbr(0)
    }
}
impl core::fmt::Debug for Rbr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Rbr").field("rbr", &self.rbr()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Rbr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Rbr {{ rbr: {=u8:?} }}", self.rbr())
    }
}
#[doc = "RS-485/EIA-485 address match. Contains the address match value for RS-485/EIA-485 mode."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rs485adrmatch(pub u32);
impl Rs485adrmatch {
    #[doc = "Contains the address match value."]
    #[must_use]
    #[inline(always)]
    pub const fn adrmatch(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Contains the address match value."]
    #[inline(always)]
    pub const fn set_adrmatch(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
}
impl Default for Rs485adrmatch {
    #[inline(always)]
    fn default() -> Rs485adrmatch {
        Rs485adrmatch(0)
    }
}
impl core::fmt::Debug for Rs485adrmatch {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Rs485adrmatch")
            .field("adrmatch", &self.adrmatch())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Rs485adrmatch {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Rs485adrmatch {{ adrmatch: {=u8:?} }}", self.adrmatch())
    }
}
#[doc = "RS-485/EIA-485 Control. Contains controls to configure various aspects of RS-485/EIA-485 modes."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rs485ctrl(pub u32);
impl Rs485ctrl {
    #[doc = "NMM enable."]
    #[must_use]
    #[inline(always)]
    pub const fn nmmen(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "NMM enable."]
    #[inline(always)]
    pub const fn set_nmmen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Receiver enable."]
    #[must_use]
    #[inline(always)]
    pub const fn rxdis(&self) -> super::vals::Rxdis {
        let val = (self.0 >> 1usize) & 0x01;
        super::vals::Rxdis::from_bits(val as u8)
    }
    #[doc = "Receiver enable."]
    #[inline(always)]
    pub const fn set_rxdis(&mut self, val: super::vals::Rxdis) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val.to_bits() as u32) & 0x01) << 1usize);
    }
    #[doc = "AAD enable."]
    #[must_use]
    #[inline(always)]
    pub const fn aaden(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "AAD enable."]
    #[inline(always)]
    pub const fn set_aaden(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Select direction control pin"]
    #[must_use]
    #[inline(always)]
    pub const fn sel(&self) -> super::vals::Sel {
        let val = (self.0 >> 3usize) & 0x01;
        super::vals::Sel::from_bits(val as u8)
    }
    #[doc = "Select direction control pin"]
    #[inline(always)]
    pub const fn set_sel(&mut self, val: super::vals::Sel) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val.to_bits() as u32) & 0x01) << 3usize);
    }
    #[doc = "Auto direction control enable."]
    #[must_use]
    #[inline(always)]
    pub const fn dctrl(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Auto direction control enable."]
    #[inline(always)]
    pub const fn set_dctrl(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Polarity control. This bit reverses the polarity of the direction control signal on the RTS (or DTR) pin."]
    #[must_use]
    #[inline(always)]
    pub const fn oinv(&self) -> super::vals::Oinv {
        let val = (self.0 >> 5usize) & 0x01;
        super::vals::Oinv::from_bits(val as u8)
    }
    #[doc = "Polarity control. This bit reverses the polarity of the direction control signal on the RTS (or DTR) pin."]
    #[inline(always)]
    pub const fn set_oinv(&mut self, val: super::vals::Oinv) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val.to_bits() as u32) & 0x01) << 5usize);
    }
}
impl Default for Rs485ctrl {
    #[inline(always)]
    fn default() -> Rs485ctrl {
        Rs485ctrl(0)
    }
}
impl core::fmt::Debug for Rs485ctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Rs485ctrl")
            .field("nmmen", &self.nmmen())
            .field("rxdis", &self.rxdis())
            .field("aaden", &self.aaden())
            .field("sel", &self.sel())
            .field("dctrl", &self.dctrl())
            .field("oinv", &self.oinv())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Rs485ctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Rs485ctrl {{ nmmen: {=bool:?}, rxdis: {:?}, aaden: {=bool:?}, sel: {:?}, dctrl: {=bool:?}, oinv: {:?} }}",
            self.nmmen(),
            self.rxdis(),
            self.aaden(),
            self.sel(),
            self.dctrl(),
            self.oinv()
        )
    }
}
#[doc = "RS-485/EIA-485 direction control delay."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rs485dly(pub u32);
impl Rs485dly {
    #[doc = "Contains the direction control (RTS or DTR) delay value. This register works in conjunction with an 8-bit counter."]
    #[must_use]
    #[inline(always)]
    pub const fn dly(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Contains the direction control (RTS or DTR) delay value. This register works in conjunction with an 8-bit counter."]
    #[inline(always)]
    pub const fn set_dly(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
}
impl Default for Rs485dly {
    #[inline(always)]
    fn default() -> Rs485dly {
        Rs485dly(0)
    }
}
impl core::fmt::Debug for Rs485dly {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Rs485dly")
            .field("dly", &self.dly())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Rs485dly {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Rs485dly {{ dly: {=u8:?} }}", self.dly())
    }
}
#[doc = "Smart Card Interface Control register. Enables and configures the Smart Card Interface feature."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Scictrl(pub u32);
impl Scictrl {
    #[doc = "Smart Card Interface Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn scien(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Smart Card Interface Enable."]
    #[inline(always)]
    pub const fn set_scien(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "NACK response disable. Only applicable in T=0."]
    #[must_use]
    #[inline(always)]
    pub const fn nackdis(&self) -> super::vals::Nackdis {
        let val = (self.0 >> 1usize) & 0x01;
        super::vals::Nackdis::from_bits(val as u8)
    }
    #[doc = "NACK response disable. Only applicable in T=0."]
    #[inline(always)]
    pub const fn set_nackdis(&mut self, val: super::vals::Nackdis) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val.to_bits() as u32) & 0x01) << 1usize);
    }
    #[doc = "Protocol selection as defined in the ISO7816-3 standard."]
    #[must_use]
    #[inline(always)]
    pub const fn protsel(&self) -> super::vals::Protsel {
        let val = (self.0 >> 2usize) & 0x01;
        super::vals::Protsel::from_bits(val as u8)
    }
    #[doc = "Protocol selection as defined in the ISO7816-3 standard."]
    #[inline(always)]
    pub const fn set_protsel(&mut self, val: super::vals::Protsel) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val.to_bits() as u32) & 0x01) << 2usize);
    }
    #[doc = "When the protocol selection T bit (above) is 0, the field controls the maximum number of retransmissions that the USART will attempt if the remote device signals NACK. When NACK has occurred this number of times plus one, the Tx Error bit in the LSR is set, an interrupt is requested if enabled, and the USART is locked until the FIFO is cleared."]
    #[must_use]
    #[inline(always)]
    pub const fn txretry(&self) -> u8 {
        let val = (self.0 >> 5usize) & 0x07;
        val as u8
    }
    #[doc = "When the protocol selection T bit (above) is 0, the field controls the maximum number of retransmissions that the USART will attempt if the remote device signals NACK. When NACK has occurred this number of times plus one, the Tx Error bit in the LSR is set, an interrupt is requested if enabled, and the USART is locked until the FIFO is cleared."]
    #[inline(always)]
    pub const fn set_txretry(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 5usize)) | (((val as u32) & 0x07) << 5usize);
    }
    #[doc = "When the protocol selection T bit (above) is 0, this field indicates the number of bit times (ETUs) by which the guard time after a character transmitted by the USART should exceed the nominal 2 bit times. 0xFF in this field may indicate that there is just a single bit after a character and 11 bit times/character"]
    #[must_use]
    #[inline(always)]
    pub const fn xtraguard(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0xff;
        val as u8
    }
    #[doc = "When the protocol selection T bit (above) is 0, this field indicates the number of bit times (ETUs) by which the guard time after a character transmitted by the USART should exceed the nominal 2 bit times. 0xFF in this field may indicate that there is just a single bit after a character and 11 bit times/character"]
    #[inline(always)]
    pub const fn set_xtraguard(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
    }
}
impl Default for Scictrl {
    #[inline(always)]
    fn default() -> Scictrl {
        Scictrl(0)
    }
}
impl core::fmt::Debug for Scictrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Scictrl")
            .field("scien", &self.scien())
            .field("nackdis", &self.nackdis())
            .field("protsel", &self.protsel())
            .field("txretry", &self.txretry())
            .field("xtraguard", &self.xtraguard())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Scictrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Scictrl {{ scien: {=bool:?}, nackdis: {:?}, protsel: {:?}, txretry: {=u8:?}, xtraguard: {=u8:?} }}",
            self.scien(),
            self.nackdis(),
            self.protsel(),
            self.txretry(),
            self.xtraguard()
        )
    }
}
#[doc = "Scratch Pad Register. Eight-bit temporary storage for software."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Scr(pub u32);
impl Scr {
    #[doc = "A readable, writable byte."]
    #[must_use]
    #[inline(always)]
    pub const fn pad(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "A readable, writable byte."]
    #[inline(always)]
    pub const fn set_pad(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
}
impl Default for Scr {
    #[inline(always)]
    fn default() -> Scr {
        Scr(0)
    }
}
impl core::fmt::Debug for Scr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Scr").field("pad", &self.pad()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Scr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Scr {{ pad: {=u8:?} }}", self.pad())
    }
}
#[doc = "Synchronous mode control register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Syncctrl(pub u32);
impl Syncctrl {
    #[doc = "Enables synchronous mode."]
    #[must_use]
    #[inline(always)]
    pub const fn sync(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Enables synchronous mode."]
    #[inline(always)]
    pub const fn set_sync(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Clock source select."]
    #[must_use]
    #[inline(always)]
    pub const fn csrc(&self) -> super::vals::Csrc {
        let val = (self.0 >> 1usize) & 0x01;
        super::vals::Csrc::from_bits(val as u8)
    }
    #[doc = "Clock source select."]
    #[inline(always)]
    pub const fn set_csrc(&mut self, val: super::vals::Csrc) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val.to_bits() as u32) & 0x01) << 1usize);
    }
    #[doc = "Falling edge sampling."]
    #[must_use]
    #[inline(always)]
    pub const fn fes(&self) -> super::vals::Fes {
        let val = (self.0 >> 2usize) & 0x01;
        super::vals::Fes::from_bits(val as u8)
    }
    #[doc = "Falling edge sampling."]
    #[inline(always)]
    pub const fn set_fes(&mut self, val: super::vals::Fes) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val.to_bits() as u32) & 0x01) << 2usize);
    }
    #[doc = "Transmit synchronization bypass in synchronous slave mode."]
    #[must_use]
    #[inline(always)]
    pub const fn tsbypass(&self) -> super::vals::Tsbypass {
        let val = (self.0 >> 3usize) & 0x01;
        super::vals::Tsbypass::from_bits(val as u8)
    }
    #[doc = "Transmit synchronization bypass in synchronous slave mode."]
    #[inline(always)]
    pub const fn set_tsbypass(&mut self, val: super::vals::Tsbypass) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val.to_bits() as u32) & 0x01) << 3usize);
    }
    #[doc = "Continuous master clock enable (used only when CSRC is 1)"]
    #[must_use]
    #[inline(always)]
    pub const fn cscen(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Continuous master clock enable (used only when CSRC is 1)"]
    #[inline(always)]
    pub const fn set_cscen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Start/stop bits"]
    #[must_use]
    #[inline(always)]
    pub const fn ssdis(&self) -> super::vals::Ssdis {
        let val = (self.0 >> 5usize) & 0x01;
        super::vals::Ssdis::from_bits(val as u8)
    }
    #[doc = "Start/stop bits"]
    #[inline(always)]
    pub const fn set_ssdis(&mut self, val: super::vals::Ssdis) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val.to_bits() as u32) & 0x01) << 5usize);
    }
    #[doc = "Continuous clock clear"]
    #[must_use]
    #[inline(always)]
    pub const fn ccclr(&self) -> super::vals::Ccclr {
        let val = (self.0 >> 6usize) & 0x01;
        super::vals::Ccclr::from_bits(val as u8)
    }
    #[doc = "Continuous clock clear"]
    #[inline(always)]
    pub const fn set_ccclr(&mut self, val: super::vals::Ccclr) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val.to_bits() as u32) & 0x01) << 6usize);
    }
}
impl Default for Syncctrl {
    #[inline(always)]
    fn default() -> Syncctrl {
        Syncctrl(0)
    }
}
impl core::fmt::Debug for Syncctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Syncctrl")
            .field("sync", &self.sync())
            .field("csrc", &self.csrc())
            .field("fes", &self.fes())
            .field("tsbypass", &self.tsbypass())
            .field("cscen", &self.cscen())
            .field("ssdis", &self.ssdis())
            .field("ccclr", &self.ccclr())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Syncctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Syncctrl {{ sync: {=bool:?}, csrc: {:?}, fes: {:?}, tsbypass: {:?}, cscen: {=bool:?}, ssdis: {:?}, ccclr: {:?} }}",
            self.sync(),
            self.csrc(),
            self.fes(),
            self.tsbypass(),
            self.cscen(),
            self.ssdis(),
            self.ccclr()
        )
    }
}
#[doc = "Transmit Enable Register. Turns off USART transmitter for use with software flow control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ter(pub u32);
impl Ter {
    #[doc = "When this bit is 1, as it is after a Reset, data written to the THR is output on the TXD pin as soon as any preceding data has been sent. If this bit cleared to 0 while a character is being sent, the transmission of that character is completed, but no further characters are sent until this bit is set again. In other words, a 0 in this bit blocks the transfer of characters from the THR or TX FIFO into the transmit shift register. Software can clear this bit when it detects that the a hardware-handshaking TX-permit signal (CTS) has gone false, or with software handshaking, when it receives an XOFF character (DC3). Software can set this bit again when it detects that the TX-permit signal has gone true, or when it receives an XON (DC1) character."]
    #[must_use]
    #[inline(always)]
    pub const fn txen(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "When this bit is 1, as it is after a Reset, data written to the THR is output on the TXD pin as soon as any preceding data has been sent. If this bit cleared to 0 while a character is being sent, the transmission of that character is completed, but no further characters are sent until this bit is set again. In other words, a 0 in this bit blocks the transfer of characters from the THR or TX FIFO into the transmit shift register. Software can clear this bit when it detects that the a hardware-handshaking TX-permit signal (CTS) has gone false, or with software handshaking, when it receives an XOFF character (DC3). Software can set this bit again when it detects that the TX-permit signal has gone true, or when it receives an XON (DC1) character."]
    #[inline(always)]
    pub const fn set_txen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
}
impl Default for Ter {
    #[inline(always)]
    fn default() -> Ter {
        Ter(0)
    }
}
impl core::fmt::Debug for Ter {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ter").field("txen", &self.txen()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ter {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ter {{ txen: {=bool:?} }}", self.txen())
    }
}
#[doc = "Transmit Holding Register. The next character to be transmitted is written here. (DLAB=0)"]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Thr(pub u32);
impl Thr {
    #[doc = "Writing to the USART Transmit Holding Register causes the data to be stored in the USART transmit FIFO. The byte will be sent when it is the oldest byte in the FIFO and the transmitter is available."]
    #[must_use]
    #[inline(always)]
    pub const fn thr(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Writing to the USART Transmit Holding Register causes the data to be stored in the USART transmit FIFO. The byte will be sent when it is the oldest byte in the FIFO and the transmitter is available."]
    #[inline(always)]
    pub const fn set_thr(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
}
impl Default for Thr {
    #[inline(always)]
    fn default() -> Thr {
        Thr(0)
    }
}
impl core::fmt::Debug for Thr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Thr").field("thr", &self.thr()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Thr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Thr {{ thr: {=u8:?} }}", self.thr())
    }
}

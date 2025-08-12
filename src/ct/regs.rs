#[doc = "Capture Control Register. The CCR controls which edges of the capture inputs are used to load the Capture Registers and whether or not an interrupt is generated when a capture takes place."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ccr(pub u32);
impl Ccr {
    #[doc = "Capture on CT16B0_CAP0 rising edge: a sequence of 0 then 1 on CT16B0_CAP0 will cause CR0 to be loaded with the contents of TC."]
    #[must_use]
    #[inline(always)]
    pub const fn cap0re(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Capture on CT16B0_CAP0 rising edge: a sequence of 0 then 1 on CT16B0_CAP0 will cause CR0 to be loaded with the contents of TC."]
    #[inline(always)]
    pub const fn set_cap0re(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Capture on CT16B0_CAP0 falling edge: a sequence of 1 then 0 on CT16B0_CAP0 will cause CR0 to be loaded with the contents of TC."]
    #[must_use]
    #[inline(always)]
    pub const fn cap0fe(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Capture on CT16B0_CAP0 falling edge: a sequence of 1 then 0 on CT16B0_CAP0 will cause CR0 to be loaded with the contents of TC."]
    #[inline(always)]
    pub const fn set_cap0fe(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Interrupt on CT16B0_CAP0 event: a CR0 load due to a CT16B0_CAP0 event will generate an interrupt."]
    #[must_use]
    #[inline(always)]
    pub const fn cap0i(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Interrupt on CT16B0_CAP0 event: a CR0 load due to a CT16B0_CAP0 event will generate an interrupt."]
    #[inline(always)]
    pub const fn set_cap0i(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Capture on CT16B0_CAP1 rising edge: a sequence of 0 then 1 on CT16B0_CAP1 will cause CR1 to be loaded with the contents of TC. This bit is reserved for 16-bit timer1 CT16B1."]
    #[must_use]
    #[inline(always)]
    pub const fn cap1re(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Capture on CT16B0_CAP1 rising edge: a sequence of 0 then 1 on CT16B0_CAP1 will cause CR1 to be loaded with the contents of TC. This bit is reserved for 16-bit timer1 CT16B1."]
    #[inline(always)]
    pub const fn set_cap1re(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Capture on CT16B0_CAP1 falling edge: a sequence of 1 then 0 on CT16B0_CAP1 will cause CR1 to be loaded with the contents of TC. This bit is reserved for 16-bit timer1 CT16B1."]
    #[must_use]
    #[inline(always)]
    pub const fn cap1fe(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Capture on CT16B0_CAP1 falling edge: a sequence of 1 then 0 on CT16B0_CAP1 will cause CR1 to be loaded with the contents of TC. This bit is reserved for 16-bit timer1 CT16B1."]
    #[inline(always)]
    pub const fn set_cap1fe(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "Interrupt on CT16B0_CAP1 event: a CR1 load due to a CT16B0_CAP1 event will generate an interrupt. This bit is reserved for 16-bit timer1 CT16B1."]
    #[must_use]
    #[inline(always)]
    pub const fn cap1i(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Interrupt on CT16B0_CAP1 event: a CR1 load due to a CT16B0_CAP1 event will generate an interrupt. This bit is reserved for 16-bit timer1 CT16B1."]
    #[inline(always)]
    pub const fn set_cap1i(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
}
impl Default for Ccr {
    #[inline(always)]
    fn default() -> Ccr {
        Ccr(0)
    }
}
impl core::fmt::Debug for Ccr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ccr")
            .field("cap0re", &self.cap0re())
            .field("cap0fe", &self.cap0fe())
            .field("cap0i", &self.cap0i())
            .field("cap1re", &self.cap1re())
            .field("cap1fe", &self.cap1fe())
            .field("cap1i", &self.cap1i())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ccr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ccr {{ cap0re: {=bool:?}, cap0fe: {=bool:?}, cap0i: {=bool:?}, cap1re: {=bool:?}, cap1fe: {=bool:?}, cap1i: {=bool:?} }}",
            self.cap0re(),
            self.cap0fe(),
            self.cap0i(),
            self.cap1re(),
            self.cap1fe(),
            self.cap1i()
        )
    }
}
#[doc = "Capture Register 0. CR0 is loaded with the value of TC when there is an event on the CT16B0_CAP0 input."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cr16(pub u32);
impl Cr16 {
    #[doc = "Timer counter capture value."]
    #[must_use]
    #[inline(always)]
    pub const fn cap(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Timer counter capture value."]
    #[inline(always)]
    pub const fn set_cap(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
}
impl Default for Cr16 {
    #[inline(always)]
    fn default() -> Cr16 {
        Cr16(0)
    }
}
impl core::fmt::Debug for Cr16 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Cr16").field("cap", &self.cap()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Cr16 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Cr16 {{ cap: {=u16:?} }}", self.cap())
    }
}
#[doc = "Count Control Register. The CTCR selects between Timer and Counter mode, and in Counter mode selects the signal and edge(s) for counting."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ctcr(pub u32);
impl Ctcr {
    #[doc = "Counter/Timer Mode. This field selects which rising PCLK edges can increment Timer's Prescale Counter (PC), or clear PC and increment Timer Counter (TC). If Counter mode is selected in the CTCR, bits 2:0 in the Capture Control Register (CCR) must be programmed as 000."]
    #[must_use]
    #[inline(always)]
    pub const fn ctm(&self) -> super::vals::Ctm {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::Ctm::from_bits(val as u8)
    }
    #[doc = "Counter/Timer Mode. This field selects which rising PCLK edges can increment Timer's Prescale Counter (PC), or clear PC and increment Timer Counter (TC). If Counter mode is selected in the CTCR, bits 2:0 in the Capture Control Register (CCR) must be programmed as 000."]
    #[inline(always)]
    pub const fn set_ctm(&mut self, val: super::vals::Ctm) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
    }
    #[doc = "Count Input Select. In counter mode (when bits 1:0 in this register are not 00), these bits select which CAP pin or comparator output is sampled for clocking. Values 0x1 and 0x3 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn cis(&self) -> super::vals::Cis {
        let val = (self.0 >> 2usize) & 0x03;
        super::vals::Cis::from_bits(val as u8)
    }
    #[doc = "Count Input Select. In counter mode (when bits 1:0 in this register are not 00), these bits select which CAP pin or comparator output is sampled for clocking. Values 0x1 and 0x3 are reserved."]
    #[inline(always)]
    pub const fn set_cis(&mut self, val: super::vals::Cis) {
        self.0 = (self.0 & !(0x03 << 2usize)) | (((val.to_bits() as u32) & 0x03) << 2usize);
    }
    #[doc = "Setting this bit to 1 enables clearing of the timer and the prescaler when the capture-edge event specified in bits 7:5 occurs."]
    #[must_use]
    #[inline(always)]
    pub const fn encc(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Setting this bit to 1 enables clearing of the timer and the prescaler when the capture-edge event specified in bits 7:5 occurs."]
    #[inline(always)]
    pub const fn set_encc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Edge select. When bit 4 is 1, these bits select which capture input edge will cause the timer and prescaler to be cleared. These bits have no effect when bit 4 is low. Values 0x2 to 0x3 and 0x6 to 0x7 are reserved."]
    #[must_use]
    #[inline(always)]
    pub const fn selcc(&self) -> super::vals::SelCc {
        let val = (self.0 >> 5usize) & 0x07;
        super::vals::SelCc::from_bits(val as u8)
    }
    #[doc = "Edge select. When bit 4 is 1, these bits select which capture input edge will cause the timer and prescaler to be cleared. These bits have no effect when bit 4 is low. Values 0x2 to 0x3 and 0x6 to 0x7 are reserved."]
    #[inline(always)]
    pub const fn set_selcc(&mut self, val: super::vals::SelCc) {
        self.0 = (self.0 & !(0x07 << 5usize)) | (((val.to_bits() as u32) & 0x07) << 5usize);
    }
}
impl Default for Ctcr {
    #[inline(always)]
    fn default() -> Ctcr {
        Ctcr(0)
    }
}
impl core::fmt::Debug for Ctcr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ctcr")
            .field("ctm", &self.ctm())
            .field("cis", &self.cis())
            .field("encc", &self.encc())
            .field("selcc", &self.selcc())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ctcr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ctcr {{ ctm: {:?}, cis: {:?}, encc: {=bool:?}, selcc: {:?} }}",
            self.ctm(),
            self.cis(),
            self.encc(),
            self.selcc()
        )
    }
}
#[doc = "External Match Register. The EMR controls the match function and the external match pins CT16B0_MAT\\[1:0\\] and CT16B1_MAT\\[1:0\\]."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Emr(pub u32);
impl Emr {
    #[doc = "External Match 0. This bit reflects the state of output CT16B0_MAT0/CT16B1_MAT0, whether or not this output is connected to its pin. When a match occurs between the TC and MR0, this bit can either toggle, go LOW, go HIGH, or do nothing. Bits EMR\\[5:4\\] control the functionality of this output. This bit is driven to the CT16B0_MAT0/CT16B1_MAT0 pins if the match function is selected in the IOCON registers (0 = LOW, 1 = HIGH)."]
    #[must_use]
    #[inline(always)]
    pub const fn em0(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "External Match 0. This bit reflects the state of output CT16B0_MAT0/CT16B1_MAT0, whether or not this output is connected to its pin. When a match occurs between the TC and MR0, this bit can either toggle, go LOW, go HIGH, or do nothing. Bits EMR\\[5:4\\] control the functionality of this output. This bit is driven to the CT16B0_MAT0/CT16B1_MAT0 pins if the match function is selected in the IOCON registers (0 = LOW, 1 = HIGH)."]
    #[inline(always)]
    pub const fn set_em0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "External Match 1. This bit reflects the state of output CT16B0_MAT1/CT16B1_MAT1, whether or not this output is connected to its pin. When a match occurs between the TC and MR1, this bit can either toggle, go LOW, go HIGH, or do nothing. Bits EMR\\[7:6\\] control the functionality of this output. This bit is driven to the CT16B0_MAT0/CT16B1_MAT0 pins if the match function is selected in the IOCON registers (0 = LOW, 1 = HIGH)."]
    #[must_use]
    #[inline(always)]
    pub const fn em1(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "External Match 1. This bit reflects the state of output CT16B0_MAT1/CT16B1_MAT1, whether or not this output is connected to its pin. When a match occurs between the TC and MR1, this bit can either toggle, go LOW, go HIGH, or do nothing. Bits EMR\\[7:6\\] control the functionality of this output. This bit is driven to the CT16B0_MAT0/CT16B1_MAT0 pins if the match function is selected in the IOCON registers (0 = LOW, 1 = HIGH)."]
    #[inline(always)]
    pub const fn set_em1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "External Match 2. This bit reflects the state of match channel 2. When a match occurs between the TC and MR2, this bit can either toggle, go LOW, go HIGH, or do nothing. Bits EMR\\[9:8\\] control the functionality of this output."]
    #[must_use]
    #[inline(always)]
    pub const fn em2(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "External Match 2. This bit reflects the state of match channel 2. When a match occurs between the TC and MR2, this bit can either toggle, go LOW, go HIGH, or do nothing. Bits EMR\\[9:8\\] control the functionality of this output."]
    #[inline(always)]
    pub const fn set_em2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "External Match 3. This bit reflects the state of output of match channel 3. When a match occurs between the TC and MR3, this bit can either toggle, go LOW, go HIGH, or do nothing. Bits EMR\\[11:10\\] control the functionality of this output."]
    #[must_use]
    #[inline(always)]
    pub const fn em3(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "External Match 3. This bit reflects the state of output of match channel 3. When a match occurs between the TC and MR3, this bit can either toggle, go LOW, go HIGH, or do nothing. Bits EMR\\[11:10\\] control the functionality of this output."]
    #[inline(always)]
    pub const fn set_em3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "External Match Control 0. Determines the functionality of External Match 0. Table 296 shows the encoding of these bits."]
    #[must_use]
    #[inline(always)]
    pub const fn emc0(&self) -> super::vals::Emc {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Emc::from_bits(val as u8)
    }
    #[doc = "External Match Control 0. Determines the functionality of External Match 0. Table 296 shows the encoding of these bits."]
    #[inline(always)]
    pub const fn set_emc0(&mut self, val: super::vals::Emc) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "External Match Control 1. Determines the functionality of External Match 1."]
    #[must_use]
    #[inline(always)]
    pub const fn emc1(&self) -> super::vals::Emc {
        let val = (self.0 >> 6usize) & 0x03;
        super::vals::Emc::from_bits(val as u8)
    }
    #[doc = "External Match Control 1. Determines the functionality of External Match 1."]
    #[inline(always)]
    pub const fn set_emc1(&mut self, val: super::vals::Emc) {
        self.0 = (self.0 & !(0x03 << 6usize)) | (((val.to_bits() as u32) & 0x03) << 6usize);
    }
    #[doc = "External Match Control 2. Determines the functionality of External Match 2."]
    #[must_use]
    #[inline(always)]
    pub const fn emc2(&self) -> super::vals::Emc {
        let val = (self.0 >> 8usize) & 0x03;
        super::vals::Emc::from_bits(val as u8)
    }
    #[doc = "External Match Control 2. Determines the functionality of External Match 2."]
    #[inline(always)]
    pub const fn set_emc2(&mut self, val: super::vals::Emc) {
        self.0 = (self.0 & !(0x03 << 8usize)) | (((val.to_bits() as u32) & 0x03) << 8usize);
    }
    #[doc = "External Match Control 3. Determines the functionality of External Match 3."]
    #[must_use]
    #[inline(always)]
    pub const fn emc3(&self) -> super::vals::Emc {
        let val = (self.0 >> 10usize) & 0x03;
        super::vals::Emc::from_bits(val as u8)
    }
    #[doc = "External Match Control 3. Determines the functionality of External Match 3."]
    #[inline(always)]
    pub const fn set_emc3(&mut self, val: super::vals::Emc) {
        self.0 = (self.0 & !(0x03 << 10usize)) | (((val.to_bits() as u32) & 0x03) << 10usize);
    }
}
impl Default for Emr {
    #[inline(always)]
    fn default() -> Emr {
        Emr(0)
    }
}
impl core::fmt::Debug for Emr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Emr")
            .field("em0", &self.em0())
            .field("em1", &self.em1())
            .field("em2", &self.em2())
            .field("em3", &self.em3())
            .field("emc0", &self.emc0())
            .field("emc1", &self.emc1())
            .field("emc2", &self.emc2())
            .field("emc3", &self.emc3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Emr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Emr {{ em0: {=bool:?}, em1: {=bool:?}, em2: {=bool:?}, em3: {=bool:?}, emc0: {:?}, emc1: {:?}, emc2: {:?}, emc3: {:?} }}",
            self.em0(),
            self.em1(),
            self.em2(),
            self.em3(),
            self.emc0(),
            self.emc1(),
            self.emc2(),
            self.emc3()
        )
    }
}
#[doc = "Interrupt Register. The IR can be written to clear interrupts. The IR can be read to identify which of eight possible interrupt sources are pending."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ir(pub u32);
impl Ir {
    #[doc = "Interrupt flag for match channel 0."]
    #[must_use]
    #[inline(always)]
    pub const fn mr0int(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Interrupt flag for match channel 0."]
    #[inline(always)]
    pub const fn set_mr0int(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Interrupt flag for match channel 1."]
    #[must_use]
    #[inline(always)]
    pub const fn mr1int(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Interrupt flag for match channel 1."]
    #[inline(always)]
    pub const fn set_mr1int(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Interrupt flag for match channel 2."]
    #[must_use]
    #[inline(always)]
    pub const fn mr2int(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Interrupt flag for match channel 2."]
    #[inline(always)]
    pub const fn set_mr2int(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Interrupt flag for match channel 3."]
    #[must_use]
    #[inline(always)]
    pub const fn mr3int(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Interrupt flag for match channel 3."]
    #[inline(always)]
    pub const fn set_mr3int(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Interrupt flag for capture channel 0 event."]
    #[must_use]
    #[inline(always)]
    pub const fn cr0int(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Interrupt flag for capture channel 0 event."]
    #[inline(always)]
    pub const fn set_cr0int(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Interrupt flag for capture channel 1 event."]
    #[must_use]
    #[inline(always)]
    pub const fn cr1int(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Interrupt flag for capture channel 1 event."]
    #[inline(always)]
    pub const fn set_cr1int(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
}
impl Default for Ir {
    #[inline(always)]
    fn default() -> Ir {
        Ir(0)
    }
}
impl core::fmt::Debug for Ir {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ir")
            .field("mr0int", &self.mr0int())
            .field("mr1int", &self.mr1int())
            .field("mr2int", &self.mr2int())
            .field("mr3int", &self.mr3int())
            .field("cr0int", &self.cr0int())
            .field("cr1int", &self.cr1int())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ir {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ir {{ mr0int: {=bool:?}, mr1int: {=bool:?}, mr2int: {=bool:?}, mr3int: {=bool:?}, cr0int: {=bool:?}, cr1int: {=bool:?} }}",
            self.mr0int(),
            self.mr1int(),
            self.mr2int(),
            self.mr3int(),
            self.cr0int(),
            self.cr1int()
        )
    }
}
#[doc = "Match Control Register. The MCR is used to control if an interrupt is generated and if the TC is reset when a Match occurs."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mcr(pub u32);
impl Mcr {
    #[doc = "Interrupt on MR0: an interrupt is generated when MR0 matches the value in the TC."]
    #[must_use]
    #[inline(always)]
    pub const fn mr0i(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Interrupt on MR0: an interrupt is generated when MR0 matches the value in the TC."]
    #[inline(always)]
    pub const fn set_mr0i(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Reset on MR0: the TC will be reset if MR0 matches it."]
    #[must_use]
    #[inline(always)]
    pub const fn mr0r(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Reset on MR0: the TC will be reset if MR0 matches it."]
    #[inline(always)]
    pub const fn set_mr0r(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Stop on MR0: the TC and PC will be stopped and TCR\\[0\\] will be set to 0 if MR0 matches the TC."]
    #[must_use]
    #[inline(always)]
    pub const fn mr0s(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Stop on MR0: the TC and PC will be stopped and TCR\\[0\\] will be set to 0 if MR0 matches the TC."]
    #[inline(always)]
    pub const fn set_mr0s(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Interrupt on MR1: an interrupt is generated when MR1 matches the value in the TC."]
    #[must_use]
    #[inline(always)]
    pub const fn mr1i(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Interrupt on MR1: an interrupt is generated when MR1 matches the value in the TC."]
    #[inline(always)]
    pub const fn set_mr1i(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Reset on MR1: the TC will be reset if MR1 matches it."]
    #[must_use]
    #[inline(always)]
    pub const fn mr1r(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Reset on MR1: the TC will be reset if MR1 matches it."]
    #[inline(always)]
    pub const fn set_mr1r(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Stop on MR1: the TC and PC will be stopped and TCR\\[0\\] will be set to 0 if MR1 matches the TC."]
    #[must_use]
    #[inline(always)]
    pub const fn mr1s(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Stop on MR1: the TC and PC will be stopped and TCR\\[0\\] will be set to 0 if MR1 matches the TC."]
    #[inline(always)]
    pub const fn set_mr1s(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Interrupt on MR2: an interrupt is generated when MR2 matches the value in the TC."]
    #[must_use]
    #[inline(always)]
    pub const fn mr2i(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Interrupt on MR2: an interrupt is generated when MR2 matches the value in the TC."]
    #[inline(always)]
    pub const fn set_mr2i(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Reset on MR2: the TC will be reset if MR2 matches it."]
    #[must_use]
    #[inline(always)]
    pub const fn mr2r(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Reset on MR2: the TC will be reset if MR2 matches it."]
    #[inline(always)]
    pub const fn set_mr2r(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "Stop on MR2: the TC and PC will be stopped and TCR\\[0\\] will be set to 0 if MR2 matches the TC."]
    #[must_use]
    #[inline(always)]
    pub const fn mr2s(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Stop on MR2: the TC and PC will be stopped and TCR\\[0\\] will be set to 0 if MR2 matches the TC."]
    #[inline(always)]
    pub const fn set_mr2s(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Interrupt on MR3: an interrupt is generated when MR3 matches the value in the TC."]
    #[must_use]
    #[inline(always)]
    pub const fn mr3i(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Interrupt on MR3: an interrupt is generated when MR3 matches the value in the TC."]
    #[inline(always)]
    pub const fn set_mr3i(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Reset on MR3: the TC will be reset if MR3 matches it."]
    #[must_use]
    #[inline(always)]
    pub const fn mr3r(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "Reset on MR3: the TC will be reset if MR3 matches it."]
    #[inline(always)]
    pub const fn set_mr3r(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "Stop on MR3: the TC and PC will be stopped and TCR\\[0\\] will be set to 0 if MR3 matches the TC."]
    #[must_use]
    #[inline(always)]
    pub const fn mr3s(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "Stop on MR3: the TC and PC will be stopped and TCR\\[0\\] will be set to 0 if MR3 matches the TC."]
    #[inline(always)]
    pub const fn set_mr3s(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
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
            .field("mr0i", &self.mr0i())
            .field("mr0r", &self.mr0r())
            .field("mr0s", &self.mr0s())
            .field("mr1i", &self.mr1i())
            .field("mr1r", &self.mr1r())
            .field("mr1s", &self.mr1s())
            .field("mr2i", &self.mr2i())
            .field("mr2r", &self.mr2r())
            .field("mr2s", &self.mr2s())
            .field("mr3i", &self.mr3i())
            .field("mr3r", &self.mr3r())
            .field("mr3s", &self.mr3s())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Mcr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Mcr {{ mr0i: {=bool:?}, mr0r: {=bool:?}, mr0s: {=bool:?}, mr1i: {=bool:?}, mr1r: {=bool:?}, mr1s: {=bool:?}, mr2i: {=bool:?}, mr2r: {=bool:?}, mr2s: {=bool:?}, mr3i: {=bool:?}, mr3r: {=bool:?}, mr3s: {=bool:?} }}",
            self.mr0i(),
            self.mr0r(),
            self.mr0s(),
            self.mr1i(),
            self.mr1r(),
            self.mr1s(),
            self.mr2i(),
            self.mr2r(),
            self.mr2s(),
            self.mr3i(),
            self.mr3r(),
            self.mr3s()
        )
    }
}
#[doc = "Match Register 0. MR0 can be enabled through the MCR to reset the TC, stop both the TC and PC, and/or generate an interrupt every time MR0 matches the TC."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mr16(pub u32);
impl Mr16 {
    #[doc = "Timer counter match value."]
    #[must_use]
    #[inline(always)]
    pub const fn match_(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Timer counter match value."]
    #[inline(always)]
    pub const fn set_match_(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
}
impl Default for Mr16 {
    #[inline(always)]
    fn default() -> Mr16 {
        Mr16(0)
    }
}
impl core::fmt::Debug for Mr16 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Mr16")
            .field("match_", &self.match_())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Mr16 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Mr16 {{ match_: {=u16:?} }}", self.match_())
    }
}
#[doc = "Prescale Counter. The 16-bit PC is a counter which is incremented to the value stored in PR. When the value in PR is reached, the TC is incremented and the PC is cleared. The PC is observable and controllable through the bus interface."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pc16(pub u32);
impl Pc16 {
    #[doc = "Prescale counter value."]
    #[must_use]
    #[inline(always)]
    pub const fn pc(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Prescale counter value."]
    #[inline(always)]
    pub const fn set_pc(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
}
impl Default for Pc16 {
    #[inline(always)]
    fn default() -> Pc16 {
        Pc16(0)
    }
}
impl core::fmt::Debug for Pc16 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pc16").field("pc", &self.pc()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pc16 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Pc16 {{ pc: {=u16:?} }}", self.pc())
    }
}
#[doc = "Prescale Register. When the Prescale Counter (below) is equal to this value, the next clock increments the TC and clears the PC."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pr16(pub u32);
impl Pr16 {
    #[doc = "Prescale value."]
    #[must_use]
    #[inline(always)]
    pub const fn pcval(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Prescale value."]
    #[inline(always)]
    pub const fn set_pcval(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
}
impl Default for Pr16 {
    #[inline(always)]
    fn default() -> Pr16 {
        Pr16(0)
    }
}
impl core::fmt::Debug for Pr16 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pr16")
            .field("pcval", &self.pcval())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pr16 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Pr16 {{ pcval: {=u16:?} }}", self.pcval())
    }
}
#[doc = "PWM Control Register. The PWMCON enables PWM mode for the external match pins CT16B0_MAT\\[1:0\\] and CT16B1_MAT\\[1:0\\]."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pwmc(pub u32);
impl Pwmc {
    #[doc = "PWM mode enable for channel0."]
    #[must_use]
    #[inline(always)]
    pub const fn pwmen0(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "PWM mode enable for channel0."]
    #[inline(always)]
    pub const fn set_pwmen0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "PWM mode enable for channel1."]
    #[must_use]
    #[inline(always)]
    pub const fn pwmen1(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "PWM mode enable for channel1."]
    #[inline(always)]
    pub const fn set_pwmen1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "PWM mode enable for channel2."]
    #[must_use]
    #[inline(always)]
    pub const fn pwmen2(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "PWM mode enable for channel2."]
    #[inline(always)]
    pub const fn set_pwmen2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "PWM mode enable for channel3."]
    #[must_use]
    #[inline(always)]
    pub const fn pwmen3(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "PWM mode enable for channel3."]
    #[inline(always)]
    pub const fn set_pwmen3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
}
impl Default for Pwmc {
    #[inline(always)]
    fn default() -> Pwmc {
        Pwmc(0)
    }
}
impl core::fmt::Debug for Pwmc {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Pwmc")
            .field("pwmen0", &self.pwmen0())
            .field("pwmen1", &self.pwmen1())
            .field("pwmen2", &self.pwmen2())
            .field("pwmen3", &self.pwmen3())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Pwmc {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Pwmc {{ pwmen0: {=bool:?}, pwmen1: {=bool:?}, pwmen2: {=bool:?}, pwmen3: {=bool:?} }}",
            self.pwmen0(),
            self.pwmen1(),
            self.pwmen2(),
            self.pwmen3()
        )
    }
}
#[doc = "Timer Counter. The 16-bit TC is incremented every PR+1 cycles of PCLK. The TC is controlled through the TCR."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Tc16(pub u32);
impl Tc16 {
    #[doc = "Timer counter value."]
    #[must_use]
    #[inline(always)]
    pub const fn tc(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Timer counter value."]
    #[inline(always)]
    pub const fn set_tc(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
}
impl Default for Tc16 {
    #[inline(always)]
    fn default() -> Tc16 {
        Tc16(0)
    }
}
impl core::fmt::Debug for Tc16 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Tc16").field("tc", &self.tc()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Tc16 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Tc16 {{ tc: {=u16:?} }}", self.tc())
    }
}
#[doc = "Timer Control Register. The TCR is used to control the Timer Counter functions. The Timer Counter can be disabled or reset through the TCR."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Tcr(pub u32);
impl Tcr {
    #[doc = "Counter enable."]
    #[must_use]
    #[inline(always)]
    pub const fn cen(&self) -> super::vals::Cen {
        let val = (self.0 >> 0usize) & 0x01;
        super::vals::Cen::from_bits(val as u8)
    }
    #[doc = "Counter enable."]
    #[inline(always)]
    pub const fn set_cen(&mut self, val: super::vals::Cen) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
    }
    #[doc = "Counter reset."]
    #[must_use]
    #[inline(always)]
    pub const fn crst(&self) -> super::vals::Crst {
        let val = (self.0 >> 1usize) & 0x01;
        super::vals::Crst::from_bits(val as u8)
    }
    #[doc = "Counter reset."]
    #[inline(always)]
    pub const fn set_crst(&mut self, val: super::vals::Crst) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val.to_bits() as u32) & 0x01) << 1usize);
    }
}
impl Default for Tcr {
    #[inline(always)]
    fn default() -> Tcr {
        Tcr(0)
    }
}
impl core::fmt::Debug for Tcr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Tcr")
            .field("cen", &self.cen())
            .field("crst", &self.crst())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Tcr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Tcr {{ cen: {:?}, crst: {:?} }}",
            self.cen(),
            self.crst()
        )
    }
}

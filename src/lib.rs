#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![no_std]
#![doc = "Peripheral access API (generated using chiptool v0.1.0 (6651cd0 2025-05-06))"]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Interrupt {
    #[doc = "0 - PIN_INT0"]
    PIN_INT0 = 0,
    #[doc = "1 - PIN_INT1"]
    PIN_INT1 = 1,
    #[doc = "2 - PIN_INT2"]
    PIN_INT2 = 2,
    #[doc = "3 - PIN_INT3"]
    PIN_INT3 = 3,
    #[doc = "4 - PIN_INT4"]
    PIN_INT4 = 4,
    #[doc = "5 - PIN_INT5"]
    PIN_INT5 = 5,
    #[doc = "6 - PIN_INT6"]
    PIN_INT6 = 6,
    #[doc = "7 - PIN_INT7"]
    PIN_INT7 = 7,
    #[doc = "8 - GINT0"]
    GINT0 = 8,
    #[doc = "9 - GINT1"]
    GINT1 = 9,
    #[doc = "14 - SSP1"]
    SSP1 = 14,
    #[doc = "15 - I2C"]
    I2C = 15,
    #[doc = "16 - CT16B0"]
    CT16B0 = 16,
    #[doc = "17 - CT16B1"]
    CT16B1 = 17,
    #[doc = "18 - CT32B0"]
    CT32B0 = 18,
    #[doc = "19 - CT32B1"]
    CT32B1 = 19,
    #[doc = "20 - SSP0"]
    SSP0 = 20,
    #[doc = "21 - USART"]
    USART = 21,
    #[doc = "22 - USB_IRQ"]
    USB_IRQ = 22,
    #[doc = "23 - USB_FIQ"]
    USB_FIQ = 23,
    #[doc = "24 - ADC"]
    ADC = 24,
    #[doc = "25 - WDT"]
    WDT = 25,
    #[doc = "26 - BOD_IRQ"]
    BOD_IRQ = 26,
    #[doc = "27 - FLASH_IRQ"]
    FLASH_IRQ = 27,
    #[doc = "30 - USBWAKEUP"]
    USBWAKEUP = 30,
}
unsafe impl cortex_m::interrupt::InterruptNumber for Interrupt {
    #[inline(always)]
    fn number(self) -> u16 {
        self as u16
    }
}
#[cfg(feature = "rt")]
mod _vectors;
#[doc = "I2C-bus controller"]
pub const I2C: i2c::I2c = unsafe { i2c::I2c::from_ptr(0x4000_0000usize as _) };
#[doc = "Windowed Watchdog Timer (WWDT)"]
pub const WWDT: wwdt::Wwdt = unsafe { wwdt::Wwdt::from_ptr(0x4000_4000usize as _) };
#[doc = "USART"]
pub const USART: usart::Usart = unsafe { usart::Usart::from_ptr(0x4000_8000usize as _) };
#[doc = "16-bit counter/timers CT16B0"]
pub const CT16B0: ct::Ct16 = unsafe { ct::Ct16::from_ptr(0x4000_c000usize as _) };
#[doc = "16-bit counter/timers CT16B1"]
pub const CT16B1: ct::Ct16 = unsafe { ct::Ct16::from_ptr(0x4001_0000usize as _) };
#[doc = "32-bit counter/timers CT32B0"]
pub const CT32B0: ct::Ct32 = unsafe { ct::Ct32::from_ptr(0x4001_4000usize as _) };
#[doc = "32-bit counter/timers CT32B1"]
pub const CT32B1: ct::Ct32 = unsafe { ct::Ct32::from_ptr(0x4001_8000usize as _) };
#[doc = "ADC"]
pub const ADC: adc::Adc = unsafe { adc::Adc::from_ptr(0x4001_c000usize as _) };
#[doc = "Power Management Unit (PMU)"]
pub const PMU: pmu::Pmu = unsafe { pmu::Pmu::from_ptr(0x4003_8000usize as _) };
#[doc = "Flash controller"]
pub const FLASHCTRL: flashctrl::Flashctrl =
    unsafe { flashctrl::Flashctrl::from_ptr(0x4003_c000usize as _) };
#[doc = "SSP/SPI"]
pub const SSP0: ssp::Ssp = unsafe { ssp::Ssp::from_ptr(0x4004_0000usize as _) };
#[doc = "I/O configuration Modification"]
pub const IOCON: iocon::Iocon = unsafe { iocon::Iocon::from_ptr(0x4004_4000usize as _) };
#[doc = "System control block"]
pub const SYSCON: syscon::Syscon = unsafe { syscon::Syscon::from_ptr(0x4004_8000usize as _) };
#[doc = "GPIO pin interrupt"]
pub const GPIO_PIN_INT: gpio::PinInt = unsafe { gpio::PinInt::from_ptr(0x4004_c000usize as _) };
pub const SSP1: ssp::Ssp = unsafe { ssp::Ssp::from_ptr(0x4005_8000usize as _) };
#[doc = "GPIO group interrupt"]
pub const GPIO_GROUP_INT0: gpio::GroupInt =
    unsafe { gpio::GroupInt::from_ptr(0x4005_c000usize as _) };
pub const GPIO_GROUP_INT1: gpio::GroupInt =
    unsafe { gpio::GroupInt::from_ptr(0x4006_0000usize as _) };
#[doc = "USB2.0 device controller"]
pub const USB: usb::Usb = unsafe { usb::Usb::from_ptr(0x4008_0000usize as _) };
#[doc = "GPIO port"]
pub const GPIO_PORT: gpio::Gpio = unsafe { gpio::Gpio::from_ptr(0x5000_0000usize as _) };
#[doc = r" Number available in the NVIC for configuring priority"]
#[cfg(feature = "rt")]
pub const NVIC_PRIO_BITS: u8 = 2;
#[cfg(feature = "rt")]
pub use Interrupt as interrupt;
#[cfg(feature = "rt")]
pub use cortex_m_rt::interrupt;
pub mod adc;
pub mod common;
pub mod ct;
pub mod flashctrl;
pub mod gpio;
pub mod i2c;
pub mod iocon;
pub mod pmu;
pub mod ssp;
pub mod syscon;
pub mod usart;
pub mod usb;
pub mod wwdt;
